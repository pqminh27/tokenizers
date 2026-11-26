use ahash::AHashMap;

/// Tokens that the merges do not rebuild from their own characters.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct PrefixAtoms {
    ids: AHashMap<String, u32>,
    max_len: usize,
}

impl PrefixAtoms {
    pub(crate) fn insert(&mut self, token: String, id: u32) {
        self.max_len = self.max_len.max(token.len());
        self.ids.insert(token, id);
    }

    pub(crate) fn len(&self) -> usize {
        self.ids.len()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }

    /// Returns the longest prefix atom that starts `sequence`, with its id.
    pub(crate) fn longest_prefix<'s>(&self, sequence: &'s str) -> Option<(&'s str, u32)> {
        for len in (1..=self.max_len.min(sequence.len())).rev() {
            if !sequence.is_char_boundary(len) {
                continue;
            }
            if let Some(&id) = self.ids.get(&sequence[..len]) {
                return Some((&sequence[..len], id));
            }
        }
        None
    }
}
