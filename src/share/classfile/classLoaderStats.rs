/*
 * Port of OpenJDK 25 HotSpot ClassLoaderStats
 * (share/classfile/classLoaderStats.hpp / classLoaderStats.cpp)
 */

/// Per-class-loader statistics entry (`ClassLoaderStats` for `jcmd VM.classloader_stats`).
#[derive(Clone, Debug, Default)]
pub struct ClassLoaderStats {
    pub class_loader_name: String,
    pub parent_name: Option<String>,
    pub classes_count: usize,
    pub chunk_sz: usize,
    pub block_sz: usize,
    pub hidden_classes_count: usize,
}
