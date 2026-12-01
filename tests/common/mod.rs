use fuse3::raw::MountHandle;
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;
use std::{env, fs};

pub struct TestEnv {
	id: String,
	handle: MountHandle,
}

impl TestEnv {
	pub async fn setup(id: &str) -> TestEnv {
		let mut base_path = env::current_dir().unwrap();
		base_path.push("mnt");
		if !base_path.is_dir() {
			fs::create_dir(&base_path).unwrap();
		}
		base_path.push(id);
		if !base_path.is_dir() {
			let _ = fs::create_dir(&base_path); //ignore error, most likely already exists
		}

		Command::new("ipfs")
			.arg("files")
			.arg("mkdir")
			.arg("-p")
			.arg(format!("/test/{}", id))
			.output()
			.unwrap();

		let handle = ipfs_mount::mount(base_path.to_str().unwrap(), &format!("/test/{}", id)).await;
		tokio::time::sleep(Duration::from_secs(1)).await;

		TestEnv {
			handle,
			id: id.to_owned(),
		}
	}

	pub async fn cleanup(self) {
		let path = self.get_path();
		self.handle.unmount().await.unwrap();

		fs::remove_dir(path).unwrap();

		Command::new("ipfs")
			.arg("files")
			.arg("rm")
			.arg("-r")
			.arg(format!("/test/{}", self.id))
			.output()
			.unwrap();
	}

	pub fn get_path(&self) -> PathBuf {
		let mut path = env::current_dir().unwrap();
		path.push("mnt");
		path.push(&self.id);
		path
	}
}
