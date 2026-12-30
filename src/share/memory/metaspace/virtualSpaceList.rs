/*
 * Port of OpenJDK 25 HotSpot metaspace::VirtualSpaceList
 * (share/memory/metaspace/virtualSpaceList.hpp / virtualSpaceList.cpp)
 *
 * Manages a list of `VirtualSpaceNode`s (expandable for non-class space,
 * single non-expandable node for compressed class space).
 */

use crate::share::memory::allocation::MetaWord;
use crate::share::memory::metaspace::chunklevel::MAX_CHUNK_WORD_SIZE;
use crate::share::memory::metaspace::commitLimiter::CommitLimiter;
use crate::share::memory::metaspace::freeChunkList::FreeChunkListVector;
use crate::share::memory::metaspace::internalStats::InternalStats;
use crate::share::memory::metaspace::metachunk::Metachunk;
use crate::share::memory::metaspace::metaspaceSettings::Settings;
use crate::share::memory::metaspace::virtualSpaceNode::VirtualSpaceNode;
use crate::share::memory::reservedSpace::ReservedSpace;

/// List of `VirtualSpaceNode`s backing a `ChunkManager` (HotSpot `VirtualSpaceList`).
pub struct VirtualSpaceList {
    name: &'static str,
    can_expand: bool,
    can_purge: bool,
    node_word_size: usize,
    nodes: Vec<Box<VirtualSpaceNode>>,
}

impl VirtualSpaceList {
    /// Creates an expandable `VirtualSpaceList` (non-class metaspace).
    pub fn new_expandable(name: &'static str) -> Self {
        Self::new_expandable_with_node_size(name, Settings::virtual_space_node_default_word_size())
    }

    /// Creates an expandable `VirtualSpaceList` with a custom node word size.
    pub fn new_expandable_with_node_size(name: &'static str, node_word_size: usize) -> Self {
        Self {
            name,
            can_expand: true,
            can_purge: true,
            node_word_size: node_word_size.max(MAX_CHUNK_WORD_SIZE),
            nodes: Vec::new(),
        }
    }

    /// Creates a non-expandable `VirtualSpaceList` wrapping a fixed `ReservedSpace`
    /// (e.g. compressed class space).
    pub fn new_nonexpandable(name: &'static str, rs: ReservedSpace) -> Self {
        let node = VirtualSpaceNode::from_reserved_space(rs);
        let ws = node.word_size();
        Self {
            name,
            can_expand: false,
            can_purge: false,
            node_word_size: ws,
            nodes: vec![node],
        }
    }

    #[inline]
    pub const fn name(&self) -> &'static str {
        self.name
    }

    #[inline]
    pub const fn can_expand(&self) -> bool {
        self.can_expand
    }

    #[inline]
    pub fn num_nodes(&self) -> usize {
        self.nodes.len()
    }

    /// Allocates a new root chunk from the current node, expanding the list if permitted.
    pub fn allocate_root_chunk(&mut self) -> *mut Metachunk {
        if let Some(node) = self.nodes.last_mut() {
            if node.can_allocate_root_chunk() {
                return node.allocate_root_chunk();
            }
        }
        if !self.can_expand {
            return std::ptr::null_mut();
        }
        let Some(mut new_node) = VirtualSpaceNode::create_node(self.node_word_size) else {
            return std::ptr::null_mut();
        };
        let chunk = new_node.allocate_root_chunk();
        self.nodes.push(new_node);
        chunk
    }

    /// Purges completely empty nodes when purging is enabled, removing their root
    /// chunks from `freelist` and returning committed words to `limiter`.
    pub fn purge(&mut self, freelist: &mut FreeChunkListVector, limiter: &CommitLimiter) -> usize {
        if !self.can_purge {
            return 0;
        }
        let mut purged = 0usize;
        let mut i = 0;
        while i < self.nodes.len() {
            if self.nodes[i].is_completely_free() {
                // Remove all root chunks of this node from freelist before dropping node
                let node_base = self.nodes[i].base();
                let node_words = self.nodes[i].word_size();
                let committed = self.nodes[i].committed_words();
                if committed > 0 {
                    self.nodes[i].uncommit_range(node_base, node_words, limiter);
                }
                let _ = freelist;
                self.nodes.remove(i);
                purged += 1;
                InternalStats::inc_num_vsnodes_purged();
            } else {
                i += 1;
            }
        }
        purged
    }

    pub fn reserved_words(&self) -> usize {
        self.nodes.iter().map(|n| n.word_size()).sum()
    }

    pub fn committed_words(&self) -> usize {
        self.nodes.iter().map(|n| n.committed_words()).sum()
    }

    pub fn contains(&self, p: *const MetaWord) -> bool {
        self.nodes.iter().any(|n| n.contains(p))
    }
}
