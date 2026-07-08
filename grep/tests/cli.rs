use assert_cmd::cargo::*;
use assert_fs::prelude::*;
use predicates::prelude::*;

#[test]
fn file_doesnt_exist() -> Result<(), Box<dyn std::error::Error>> {
    let mut cmd = cargo_bin_cmd!("grep");
    cmd.arg("foobar").arg("test/file/doesnt/exist");
    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("could not read file"));
    Ok(())
}

#[test]
fn find_content_in_file() -> Result<(), Box<dyn std::error::Error>> {
    let file = assert_fs::NamedTempFile::new("sample.txt")?;
    file.write_str("A test\nActual content\nMore content\nAnother test")?;

    let mut cmd = cargo_bin_cmd!("grep");
    cmd.arg(file.path()).arg("test");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("A test"));

    Ok(())
}


#[test]
#[should_panic]
fn empty_pattern() {
    let mut result = Vec::new();
    grep::find_matches("content", "", &mut result);
}

#[test]
fn find_a_match() {
    let mut result = Vec::new();
    grep::find_matches("lorem ipsum\ndolor sit aamet", "lorem", &mut result);
    assert_eq!(result, b"lorem ipsum\n");
}