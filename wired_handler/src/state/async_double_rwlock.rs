use crate::{
    State, StateAsyncGet, StateAsyncGetCloned, StateAsyncGetMut, StateAsyncGetMutOrInsert,
    StateAsyncInsert, StateAsyncRemoveGetCloned,
};

use std::{
    any::{Any, TypeId},
    ops::{Deref, DerefMut},
    sync::Arc,
};

use rustc_hash::FxHashMap;
use tokio::sync::{OwnedRwLockWriteGuard, RwLock};

type SyncedAny = Arc<dyn Any + Send + Sync>;

/// `State` to be shared between async tasks. Utilizes `tokio`'s `RwLock` for concurrency
#[derive(Debug, Clone, Default, State)]
pub struct AsyncDoubleRwLockState(Arc<RwLock<FxHashMap<TypeId, SyncedAny>>>);

impl AsyncDoubleRwLockState {
    /// Creates a new `AsyncDoubleRwLockState`
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    async fn internal_get_arc<T: 'static + Send + Sync>(&self) -> Option<Arc<RwLock<T>>> {
        let data = { self.0.read().await.get(&TypeId::of::<T>())?.clone() };

        data.downcast().ok()
    }

    async fn internal_get_mut<T: 'static + Send + Sync>(&self) -> Option<OwnedRwLockWriteGuard<T>> {
        let data = self.internal_get_arc().await?;

        Some(data.write_owned().await)
    }
}

impl StateAsyncGet for AsyncDoubleRwLockState {
    async fn get<T: 'static + Send + Sync>(&self) -> Option<impl Deref<Target = T>> {
        let data = self.internal_get_arc().await?;

        Some(data.read_owned().await)
    }

    async fn exists<T: 'static + Send + Sync>(&self) -> bool {
        self.0.read().await.contains_key(&TypeId::of::<T>())
    }
}

impl StateAsyncGetMut for AsyncDoubleRwLockState {
    async fn get_mut<T: 'static + Send + Sync>(&self) -> Option<impl DerefMut<Target = T>> {
        self.internal_get_mut().await
    }
}

impl StateAsyncGetCloned for AsyncDoubleRwLockState {
    async fn get_cloned<T: 'static + Send + Sync + Clone>(&self) -> Option<T> {
        self.get::<T>().await.map(|data| data.clone())
    }
}

impl StateAsyncInsert for AsyncDoubleRwLockState {
    async fn insert<T: 'static + Send + Sync>(&self, data: T) {
        if let Some(mut current_data) = self.get_mut::<T>().await {
            *current_data = data;
            return;
        }

        let mut map_rw = self.0.write().await;

        // needed to prevent a race condition that would occur if someone
        // inserted data between the read and write lock
        if let Some(existing_data) = map_rw.get(&TypeId::of::<T>()) {
            let existing_data = existing_data.clone();

            // drop the write lock of the map so it's free before waiting for T's write lock
            // (which could lead to a deadlock when something else tries to lock the map)
            drop(map_rw);

            let mut existing_data_lock = existing_data
                .downcast::<RwLock<T>>()
                .expect("downcast always works")
                .write_owned()
                .await;

            *existing_data_lock = data;

            return;
        }

        map_rw.insert(TypeId::of::<T>(), Arc::new(RwLock::new(data)));
    }

    async fn remove<T: 'static + Send + Sync>(&self) {
        self.0.write().await.remove(&TypeId::of::<T>());
    }
}

impl StateAsyncRemoveGetCloned for AsyncDoubleRwLockState {
    async fn remove_get_cloned<T: 'static + Send + Sync + Clone>(&self) -> Option<T> {
        let data_arc = self
            .0
            .write()
            .await
            .remove(&TypeId::of::<T>())?
            .downcast::<RwLock<T>>()
            .ok()?;

        Some(match Arc::try_unwrap(data_arc) {
            Ok(rwlock_data) => rwlock_data.into_inner(),
            Err(arc_data) => T::clone(&*arc_data.read().await),
        })
    }
}

impl StateAsyncGetMutOrInsert for AsyncDoubleRwLockState {
    async fn get_mut_or_insert_with<T: 'static + Send + Sync>(
        &self,
        get_data: impl FnOnce() -> T + std::marker::Send,
    ) -> impl DerefMut<Target = T> {
        if let Some(current_data) = self.internal_get_mut::<T>().await {
            return current_data;
        }

        let mut map_rw = self.0.write().await;

        // needed to prevent a race condition that would occur if someone
        // inserted data between the read and write lock
        if let Some(existing_data) = map_rw.get(&TypeId::of::<T>()) {
            let existing_data = existing_data.clone();

            // drop the write lock of the map so it's free before waiting for T's write lock
            // (which could lead to a deadlock when something else tries to lock the map)
            drop(map_rw);

            return existing_data
                .downcast::<RwLock<T>>()
                .expect("downcast always works")
                .write_owned()
                .await;
        }

        let inserted_data = Arc::new(RwLock::new(get_data()));
        map_rw.insert(TypeId::of::<T>(), inserted_data.clone());

        inserted_data.write_owned().await
    }
}
