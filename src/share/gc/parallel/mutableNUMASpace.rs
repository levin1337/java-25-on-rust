/* Port of OpenJDK 25 HotSpot gc/parallel/mutableNUMASpace */
#[derive(Clone, Debug, Default)]
pub struct MutableNUMASpace { pub lgrp_spaces: Vec<usize> }
