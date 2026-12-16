use crate::model::Track;

/// What happens when the queue reaches its end.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Repeat {
    #[default]
    Off,
    All,
    One,
}

/// Ordered playback queue with a cursor.
///
/// The queue is a pure state machine: no threads, no audio, no I/O. Shuffle is
/// deliberately *not* implemented here yet; the caller may reorder the items
/// before handing them to the queue, and a seeded shuffle will be added with
/// the property tests described in the QA plan.
#[derive(Debug, Default, Clone)]
pub struct Queue {
    items: Vec<Track>,
    current: Option<usize>,
    repeat: Repeat,
}

impl Queue {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_items(&mut self, items: Vec<Track>) {
        self.items = items;
        self.current = if self.items.is_empty() { None } else { Some(0) };
    }

    #[must_use]
    pub fn items(&self) -> &[Track] {
        &self.items
    }

    #[must_use]
    pub fn current(&self) -> Option<&Track> {
        self.current.and_then(|i| self.items.get(i))
    }

    #[must_use]
    pub fn current_index(&self) -> Option<usize> {
        self.current
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.items.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    #[must_use]
    pub fn repeat(&self) -> Repeat {
        self.repeat
    }

    pub fn set_repeat(&mut self, repeat: Repeat) {
        self.repeat = repeat;
    }

    /// Moves the cursor to `index` when it is in bounds.
    pub fn select(&mut self, index: usize) {
        if index < self.items.len() {
            self.current = Some(index);
        }
    }

    /// Inserts a track right after the current one (or at the front).
    pub fn play_next(&mut self, track: Track) {
        let at = self.current.map_or(0, |i| i + 1);
        self.items.insert(at, track);
        if self.current.is_none() {
            self.current = Some(0);
        }
    }

    /// Appends a track and starts it if nothing is playing.
    pub fn push_back(&mut self, track: Track) {
        self.items.push(track);
        if self.current.is_none() {
            self.current = Some(0);
        }
    }

    /// Advances after the current track ended, honouring repeat.
    ///
    /// Returns the new current track, or `None` when playback should stop.
    pub fn advance(&mut self) -> Option<&Track> {
        let current = self.current?;
        if self.repeat == Repeat::One {
            return self.items.get(current);
        }
        let next = current + 1;
        if next < self.items.len() {
            self.current = Some(next);
        } else if self.repeat == Repeat::All && !self.items.is_empty() {
            self.current = Some(0);
        } else {
            self.current = None;
        }
        self.current()
    }

    /// Moves to the previous track, if any.
    pub fn previous(&mut self) -> Option<&Track> {
        let current = self.current?;
        if current > 0 {
            self.current = Some(current - 1);
        }
        self.current()
    }

    /// Removes an item by index, keeping the cursor on the same track when
    /// possible. Removing the current track advances to the next one.
    pub fn remove(&mut self, index: usize) -> Option<Track> {
        if index >= self.items.len() {
            return None;
        }
        let removed = self.items.remove(index);
        if let Some(current) = self.current {
            if index < current {
                self.current = Some(current - 1);
            } else if index == current {
                self.current = if self.items.is_empty() {
                    None
                } else if current >= self.items.len() {
                    Some(self.items.len() - 1)
                } else {
                    Some(current)
                };
            }
        }
        Some(removed)
    }

    /// Removes everything after the current track.
    pub fn clear_upcoming(&mut self) {
        if let Some(current) = self.current {
            self.items.truncate(current + 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::VideoId;

    fn track(id: &str) -> Track {
        Track::new(VideoId::parse(id).unwrap(), id, "artist")
    }

    #[test]
    fn empty_queue_has_no_current() {
        let mut queue = Queue::new();
        assert!(queue.current().is_none());
        assert!(queue.advance().is_none());
    }

    #[test]
    fn advance_walks_the_queue_and_stops() {
        let mut queue = Queue::new();
        queue.set_items(vec![track("aaaaaaaaaaa"), track("bbbbbbbbbbb")]);
        assert_eq!(queue.current().unwrap().video_id.as_str(), "aaaaaaaaaaa");
        assert_eq!(queue.advance().unwrap().video_id.as_str(), "bbbbbbbbbbb");
        assert!(queue.advance().is_none());
    }

    #[test]
    fn repeat_all_wraps() {
        let mut queue = Queue::new();
        queue.set_items(vec![track("aaaaaaaaaaa"), track("bbbbbbbbbbb")]);
        queue.set_repeat(Repeat::All);
        queue.advance();
        assert_eq!(queue.advance().unwrap().video_id.as_str(), "aaaaaaaaaaa");
    }

    #[test]
    fn repeat_one_stays() {
        let mut queue = Queue::new();
        queue.set_items(vec![track("aaaaaaaaaaa"), track("bbbbbbbbbbb")]);
        queue.set_repeat(Repeat::One);
        assert_eq!(queue.advance().unwrap().video_id.as_str(), "aaaaaaaaaaa");
    }

    #[test]
    fn play_next_inserts_after_current() {
        let mut queue = Queue::new();
        queue.set_items(vec![track("aaaaaaaaaaa"), track("bbbbbbbbbbb")]);
        queue.play_next(track("ccccccccccc"));
        let ids: Vec<_> = queue.items().iter().map(|t| t.video_id.as_str()).collect();
        assert_eq!(ids, ["aaaaaaaaaaa", "ccccccccccc", "bbbbbbbbbbb"]);
        assert_eq!(queue.current().unwrap().video_id.as_str(), "aaaaaaaaaaa");
    }

    #[test]
    fn removing_before_current_keeps_current_track() {
        let mut queue = Queue::new();
        queue.set_items(vec![
            track("aaaaaaaaaaa"),
            track("bbbbbbbbbbb"),
            track("ccccccccccc"),
        ]);
        queue.advance();
        queue.remove(0);
        assert_eq!(queue.current().unwrap().video_id.as_str(), "bbbbbbbbbbb");
    }

    #[test]
    fn removing_current_advances_within_bounds() {
        let mut queue = Queue::new();
        queue.set_items(vec![track("aaaaaaaaaaa"), track("bbbbbbbbbbb")]);
        queue.remove(0);
        assert_eq!(queue.current().unwrap().video_id.as_str(), "bbbbbbbbbbb");
        queue.remove(0);
        assert!(queue.current().is_none());
    }

    #[test]
    fn select_moves_within_bounds_only() {
        let mut queue = Queue::new();
        queue.set_items(vec![track("aaaaaaaaaaa"), track("bbbbbbbbbbb")]);
        queue.select(1);
        assert_eq!(queue.current().unwrap().video_id.as_str(), "bbbbbbbbbbb");
        queue.select(9);
        assert_eq!(queue.current().unwrap().video_id.as_str(), "bbbbbbbbbbb");
    }

    #[test]
    fn clear_upcoming_keeps_current() {
        let mut queue = Queue::new();
        queue.set_items(vec![
            track("aaaaaaaaaaa"),
            track("bbbbbbbbbbb"),
            track("ccccccccccc"),
        ]);
        queue.advance();
        queue.clear_upcoming();
        assert_eq!(queue.len(), 2);
        assert_eq!(queue.current().unwrap().video_id.as_str(), "bbbbbbbbbbb");
    }
}
