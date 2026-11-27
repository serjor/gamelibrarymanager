//! Marks the games one at a time, or a range with the shift key.
//!
//! It lives out of the table and out of the wall because the two share the
//! same selection: if each one kept its own anchor, a change of view in the
//! middle of a range would give two different results for the same action.

use std::collections::HashSet;

use domain::GameId;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct Selection {
    selected: HashSet<GameId>,
    /// The game from which the range of the next shift-click counts.
    ///
    /// It is the game and not its position: a sort between two clicks moves
    /// the game, and a position would then point at another game.
    anchor: Option<GameId>,
}

impl Selection {
    pub(crate) fn contains(&self, game_id: GameId) -> bool {
        self.selected.contains(&game_id)
    }

    pub(crate) fn len(&self) -> usize {
        self.selected.len()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.selected.is_empty()
    }

    /// Empties the selection, and the anchor with it: a range must not start
    /// from a game that is no longer marked.
    pub(crate) fn clear(&mut self) {
        self.selected.clear();
        self.anchor = None;
    }

    /// A click on the box of the game at `index` of `shown`, which is the list
    /// in front of the user, already filtered and sorted.
    ///
    /// With the shift key and an anchor in the list, all of the range is
    /// marked, which is what the user has just pointed at with the mouse. With
    /// no shift key, the game changes alone and becomes the anchor.
    pub(crate) fn click(&mut self, shown: &[GameId], index: usize, with_shift: bool) {
        let Some(&game_id) = shown.get(index) else {
            return;
        };

        let anchor = self
            .anchor
            .and_then(|anchor| shown.iter().position(|&id| id == anchor));
        if with_shift && let Some(anchor) = anchor {
            let (from, to) = (anchor.min(index), anchor.max(index));
            self.selected.extend(shown[from..=to].iter().copied());
            return;
        }

        self.anchor = Some(game_id);
        if !self.selected.remove(&game_id) {
            self.selected.insert(game_id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(count: usize) -> Vec<GameId> {
        (0..count).map(|_| GameId::new()).collect()
    }

    #[test]
    fn a_click_marks_one_game_and_a_second_click_clears_it() {
        let shown = ids(3);
        let mut selection = Selection::default();
        selection.click(&shown, 1, false);
        assert!(selection.contains(shown[1]));
        assert_eq!(selection.len(), 1);
        selection.click(&shown, 1, false);
        assert!(selection.is_empty());
    }

    #[test]
    fn with_the_shift_key_it_marks_all_of_the_range_and_not_one_game() {
        let shown = ids(4);
        let mut selection = Selection::default();
        selection.click(&shown, 0, false);
        selection.click(&shown, 3, true);
        assert_eq!(selection.len(), 4);
        for id in &shown {
            assert!(selection.contains(*id));
        }
    }

    #[test]
    fn the_range_goes_up_as_well_as_down() {
        let shown = ids(5);
        let mut selection = Selection::default();
        selection.click(&shown, 3, false);
        selection.click(&shown, 1, true);
        assert_eq!(selection.len(), 3);
        assert!(!selection.contains(shown[0]));
        assert!(!selection.contains(shown[4]));
    }

    #[test]
    fn with_no_anchor_the_shift_key_marks_one_game() {
        let shown = ids(3);
        let mut selection = Selection::default();
        selection.click(&shown, 2, true);
        assert_eq!(selection.len(), 1);

        // An anchor that the filter took out of the list is no anchor.
        let mut selection = Selection::default();
        selection.click(&shown, 0, false);
        selection.click(&shown[1..], 1, true);
        assert_eq!(selection.len(), 2);
        assert!(selection.contains(shown[2]));
        assert!(!selection.contains(shown[1]));
    }

    #[test]
    fn the_anchor_is_the_game_so_that_a_sort_between_two_clicks_does_not_move_it() {
        let shown = ids(4);
        let mut selection = Selection::default();
        selection.click(&shown, 0, false);
        // The sort puts the anchor at the end.
        let sorted = vec![shown[1], shown[2], shown[3], shown[0]];
        selection.click(&sorted, 2, true);
        assert_eq!(selection.len(), 2);
        assert!(selection.contains(shown[0]));
        assert!(selection.contains(shown[3]));
    }

    #[test]
    fn to_clear_removes_the_anchor_too() {
        let shown = ids(3);
        let mut selection = Selection::default();
        selection.click(&shown, 0, false);
        selection.clear();
        selection.click(&shown, 2, true);
        assert_eq!(selection.len(), 1);
    }
}
