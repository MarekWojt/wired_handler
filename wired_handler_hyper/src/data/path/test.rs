use wired_handler::StateSyncMutableInsert;

use crate::{
    prelude::*,
    state::{
        context::HttpRequestContext, global_state::GlobalState, request_state::RequestState,
        session_state::SessionState,
    },
};

fn context_with_path(path: &str) -> HttpRequestContext {
    let mut request_state = RequestState::default();
    request_state.insert(path.to_string());
    HttpRequestContext::from_states(
        GlobalState::default(),
        SessionState::default(),
        request_state,
    )
}

#[test]
#[allow(clippy::too_many_lines)]
fn test() {
    let cases: &[(&str, &[&str])] = &[
        ("", &[]),
        ("/", &[]),
        ("//////", &[]),
        ("/test", &["test"]),
        ("test/bla", &["test", "bla"]),
        ("/test/bla", &["test", "bla"]),
        (
            "/test/first/second/last",
            &["test", "first", "second", "last"],
        ),
        (
            "/test/first//second////last",
            &["test", "first", "second", "last"],
        ),
        (
            "/test/first//second////last//////",
            &["test", "first", "second", "last"],
        ),
        (
            "//////test/first//second////last//////",
            &["test", "first", "second", "last"],
        ),
    ];

    for (input, expected) in cases {
        // forward
        let mut ctx = context_with_path(input);
        let path = ctx.remaining_path_mut();
        for element in *expected {
            assert_eq!(Some(*element), path.peek(), "forward peek: {input}");
            assert_eq!(Some(*element), path.next().as_deref(), "forward: {input}");
        }
        assert_eq!(None, path.peek(), "forward exhausted: {input}");
        assert_eq!(None, path.next().as_deref(), "forward exhausted: {input}");
        assert_eq!(None, path.next().as_deref(), "forward fused: {input}");

        // backwards
        let mut ctx = context_with_path(input);
        let path = ctx.remaining_path_mut();
        for element in expected.iter().rev() {
            assert_eq!(Some(*element), path.peek_back(), "back peek: {input}");
            assert_eq!(Some(*element), path.next_back().as_deref(), "back: {input}");
        }
        assert_eq!(None, path.peek_back(), "back exhausted: {input}");
        assert_eq!(None, path.next_back().as_deref(), "back exhausted: {input}");
        assert_eq!(None, path.next_back().as_deref(), "back fused: {input}");

        // alternating
        let mut ctx = context_with_path(input);
        let path = ctx.remaining_path_mut();
        let mut front = 0;
        let mut back = expected.len();

        while front < back {
            assert_eq!(
                Some(expected[front]),
                path.next().as_deref(),
                "{input} alternating"
            );
            front += 1;

            if front >= back {
                break;
            }

            back -= 1;
            assert_eq!(
                Some(expected[back]),
                path.next_back().as_deref(),
                "{input} alternating"
            );
        }
        assert_eq!(
            None,
            path.next().as_deref(),
            "{input} alternating exhausted"
        );
    }
}
