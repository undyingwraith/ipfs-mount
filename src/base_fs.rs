use fuse3::path::prelude::*;
use std::path::Path;

pub trait ReadonlyBaseFs {
	fn stat(&self, path: &Path) -> Option<FileAttr>;

	fn read(&self, path: &Path, offset: u64, size: u32) -> Vec<u8>;

	fn ls(&self, path: &Path) -> Vec<String>;
}

pub trait WriteableBaseFs {
	fn write(&self, path: &Path, offset: u64, data: &[u8]);

	fn create(&self, path: &Path);

	fn mkdir(&self, path: &Path);

	fn mv(&self, source: &Path, target: &Path);

	fn rm(&self, path: &Path);

	fn rmdir(&self, path: &Path);
}
