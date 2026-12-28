//! UI-facing re-exports of the headless legality model, plus the one
//! editor-only slot-reordering helper.

pub use crate::build::{FolderSelections, FolderUsage, MAX_COPIES_PER_PART, MAX_PATCH_CARD56_MB};

/// New index of an element originally at `i` after an ordered move that takes
/// the element at `from` and reinserts it at `to`.
pub fn reorder_index(i: usize, from: usize, to: usize) -> usize {
    if i == from {
        to
    } else if from < to && i > from && i <= to {
        i - 1
    } else if from > to && i >= to && i < from {
        i + 1
    } else {
        i
    }
}

/// Where each of `size` places goes when place `i` gets what `order[i]` held;
/// `None` unless `order` names every place once.
pub fn inverse_order(order: &[usize], size: usize) -> Option<Vec<usize>> {
    if order.len() != size {
        return None;
    }
    let mut places = vec![None; size];
    for (to, &from) in order.iter().enumerate() {
        if places.get_mut(from)?.replace(to).is_some() {
            return None;
        }
    }
    places.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::inverse_order;

    #[test]
    fn an_order_is_inverted() {
        assert_eq!(inverse_order(&[2, 0, 1], 3), Some(vec![1, 2, 0]));
    }

    #[test]
    fn an_order_names_every_place_once() {
        assert_eq!(inverse_order(&[0, 0, 1], 3), None);
        assert_eq!(inverse_order(&[0, 1, 3], 3), None);
        assert_eq!(inverse_order(&[0, 1], 3), None);
    }
}
