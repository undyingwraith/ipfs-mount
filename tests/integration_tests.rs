use std::{panic::AssertUnwindSafe, time::Duration};

use futures_util::FutureExt;
use tokio::{fs, process::Command, time::timeout};

mod common;

#[ignore]
#[tokio::test]
async fn can_write_and_read_file() {
	let env = common::TestEnv::setup("can_write_and_read_file").await;

	let mut path = env.get_path();
	path.push("test.txt");
	fs::write(&path, "test").await.unwrap();
	assert!(false);
	let content = fs::read(&path).await.unwrap();

	assert_eq!("test", String::from_utf8(content).unwrap());

	env.cleanup().await;
}

#[ignore]
#[tokio::test]
async fn can_write_file() {
	let tenv = common::TestEnv::setup("can_write_file").await;
	let env = &tenv;

	tokio::time::sleep(Duration::from_secs(5)).await;

	let res = AssertUnwindSafe(async move {
		let path = env.get_path().join("test.txt");
		timeout(Duration::from_secs(30), fs::write(&path, b"test"))
			.await
			.unwrap()
			.unwrap();
	})
	.catch_unwind()
	.await;

	tenv.cleanup().await;

	if let Err(e) = res {
		panic!("{:?}", e);
	}
}

#[tokio::test]
async fn can_touch_file() {
	let env = common::TestEnv::setup("can_touch_file").await;

	let path = env.get_path().join("test.txt");
	let res = Command::new("touch").arg(&path).output().await.unwrap();

	assert!(res.status.success());
	assert!(path.is_file());

	env.cleanup().await;
}

#[tokio::test]
async fn can_mkdir() {
	let env = common::TestEnv::setup("can_mkdir").await;

	let path1 = env.get_path().join("testdir1");
	let res = Command::new("mkdir").arg(&path1).output().await.unwrap();

	println!("{}", String::from_utf8(res.stderr).unwrap());
	println!("{}", String::from_utf8(res.stdout).unwrap());
	assert!(res.status.success());
	assert!(path1.is_dir());

	let path2 = env.get_path().join("testdir2");
	let res = timeout(Duration::from_mins(1), fs::create_dir(&path2)).await;

	assert!(res.is_ok());
	assert!(path2.is_dir());

	env.cleanup().await;
}

#[tokio::test]
async fn can_setup_and_teardown() {
	let env = common::TestEnv::setup("can_setup_and_teardown").await;
	env.cleanup().await;
}
