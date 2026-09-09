use std::iter::FusedIterator;

/// Stores the part of the path that hasn't been used
#[derive(Debug)]
pub struct RemainingPath {
    path: String,
    start: usize,
    end: usize,
}

impl RemainingPath {
    pub fn new(path: String) -> Self {
        Self {
            start: 0,
            end: path.len(),
            path,
        }
    }

    pub fn full_path(&self) -> &str {
        &self.path
    }

    pub fn as_str(&self) -> &str {
        &self.path[self.start..self.end]
    }

    /// Returns the next element without changing the remaining path
    pub fn peek(&self) -> Option<&str> {
        self.as_str().split('/').find(|element| !element.is_empty())
    }

    /// Returns the last element without changing the remaining path
    pub fn peek_back(&self) -> Option<&str> {
        self.as_str()
            .rsplit('/')
            .find(|element| !element.is_empty())
    }
}

impl Iterator for RemainingPath {
    type Item = String;
    fn next(&mut self) -> Option<Self::Item> {
        let trimmed = self.as_str().trim_start_matches('/');
        let next_element_len = trimmed.find('/').unwrap_or(trimmed.len());
        let next_element = &trimmed[..next_element_len];

        if next_element.is_empty() {
            return None;
        }

        let trimmed_start = self.end - trimmed.len();
        let new_start = trimmed_start + next_element_len;

        let next_element = next_element.to_owned();

        self.start = new_start;

        Some(next_element)
    }
}

impl FusedIterator for RemainingPath {}

impl DoubleEndedIterator for RemainingPath {
    fn next_back(&mut self) -> Option<Self::Item> {
        let trimmed = self.as_str().trim_end_matches('/');
        let last_element_start = trimmed.rfind('/').map_or(0, |index| index + 1);
        let last_element = &trimmed[last_element_start..];

        if last_element.is_empty() {
            return None;
        }

        let new_end = self.start + last_element_start;

        let last_element = last_element.to_owned();

        self.end = new_end;

        Some(last_element)
    }
}
