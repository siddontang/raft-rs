// Copyright 2026 TiKV Project Authors. Licensed under Apache-2.0.

use raft::eraftpb::{Entry, EntryType, HardState};

/// Prost 0.14 derives `Copy` for `HardState`. The Prost 0.11 generator does not.
pub fn copy_hard_state(hs: &HardState) -> HardState {
    *hs
}

/// The wrapper accessor must not call the deprecated `from_i32`.
pub fn entry_type(entry: &Entry) -> EntryType {
    entry.get_entry_type()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_code_targets_prost_0_14() {
        let mut hs = HardState::default();
        hs.set_term(3);
        assert_eq!(copy_hard_state(&hs).get_term(), 3);

        let mut entry = Entry::default();
        entry.set_entry_type(EntryType::EntryConfChangeV2);
        assert_eq!(entry_type(&entry), EntryType::EntryConfChangeV2);
    }
}
