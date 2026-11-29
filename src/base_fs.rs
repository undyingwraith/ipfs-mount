use fuse3::path::prelude::*;
use std::path::PathBuf;

pub trait ReadonlyBaseFs {
	fn stat(&self, path: &PathBuf) -> Option<FileAttr>;

	fn read(&self, path: &PathBuf, offset: u64, size: u32) -> Vec<u8>;

	fn ls(&self, path: &PathBuf) -> Vec<String>;
}

pub trait WriteableBaseFs {
	fn write(&self, path: &PathBuf, offset: u64, data: &[u8]);

	fn create(&self, path: &PathBuf);

	fn mkdir(&self, path: &PathBuf);

	fn mv(&self, source: &PathBuf, target: &PathBuf);

	fn rm(&self, path: &PathBuf);

	fn rmdir(&self, path: &PathBuf);
}
