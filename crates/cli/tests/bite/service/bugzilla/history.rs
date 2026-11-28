use super::*;

#[test]
fn required_args() {
    // missing IDs
    cmd!("bite bugzilla history")
        .assert()
        .stdout("")
        .stderr(predicate::str::contains(
            "required arguments were not provided",
        ))
        .failure()
        .code(2);
}

#[tokio::test]
async fn nonexistent_bug() {
    let server = start_server().await;

    server
        .respond(404, TEST_DATA.join("errors/nonexistent-bug.json"))
        .await;

    cmd!("bite bugzilla history 1")
        .assert()
        .stdout("")
        .stderr(predicate::str::diff("Error: bugzilla: Bug #1 does not exist.").trim())
        .failure();
}

#[tokio::test]
async fn nonexistent() {
    let server = start_server().await;

    server
        .respond(200, TEST_DATA.join("history/nonexistent.json"))
        .await;

    cmd!("bite bugzilla history 1")
        .assert()
        .stdout("")
        .stderr("")
        .success();
}

#[tokio::test]
async fn single_bug() {
    let server = start_server().await;

    server
        .respond(200, TEST_DATA.join("history/single-bug.json"))
        .await;

    let expected = indoc::indoc! {"
        Bug: 1 ===================================================================================
        Changes made by user1@bugbite.test, 2024-03-13T14:22:39Z
        ------------------------------------------------------------------------------------------
        summary: old summary -> new summary

        Changes made by user2@bugbite.test, 2024-03-13T14:45:08Z
        ------------------------------------------------------------------------------------------
        blocks: +100

        Changes made by user1@bugbite.test, 2024-03-15T03:11:09Z
        ------------------------------------------------------------------------------------------
        blocks: -100
    "};

    cmd!("bite bugzilla history 1")
        .assert()
        .stdout(predicate::str::diff(expected))
        .stderr("")
        .success();

    // pull id from stdin
    cmd!("bite bugzilla history -")
        .write_stdin("1\n")
        .assert()
        .stdout(predicate::str::diff(expected))
        .stderr("")
        .success();
}

#[tokio::test]
async fn multiple_bugs() {
    let server = start_server().await;

    server
        .respond(200, TEST_DATA.join("history/multiple-bugs.json"))
        .await;

    let expected = indoc::indoc! {"
        Bug: 1 ===================================================================================
        Changes made by bugbite@bugbite.test, 2024-08-20T03:08:52Z
        ------------------------------------------------------------------------------------------
        summary: old summary -> new summary

        Changes made by bugbite@bugbite.test, 2024-08-20T03:09:30Z
        ------------------------------------------------------------------------------------------
        blocks: +100

        Changes made by bugbite@bugbite.test, 2024-08-20T03:11:09Z
        ------------------------------------------------------------------------------------------
        blocks: -100

        Bug: 2 ===================================================================================
        Changes made by bugbite@bugbite.test, 2024-09-22T05:12:33Z
        ------------------------------------------------------------------------------------------
        depends_on: +1
    "};

    cmd!("bite bugzilla history 1 2")
        .assert()
        .stdout(predicate::str::diff(expected))
        .stderr("")
        .success();

    // pull ids from stdin
    cmd!("bite bugzilla history -")
        .write_stdin("1\n2\n")
        .assert()
        .stdout(predicate::str::diff(expected))
        .stderr("")
        .success();
}

#[tokio::test]
async fn creator() {
    let server = start_server().await;

    server
        .respond(200, TEST_DATA.join("history/single-bug.json"))
        .await;

    for opt in ["-R", "--creator"] {
        cmd!("bite bugzilla history 1")
            .args([opt, "user1"])
            .assert()
            .stdout(predicate::str::diff(indoc::indoc! {"
                Bug: 1 ===================================================================================
                Changes made by user1@bugbite.test, 2024-03-13T14:22:39Z
                ------------------------------------------------------------------------------------------
                summary: old summary -> new summary

                Changes made by user1@bugbite.test, 2024-03-15T03:11:09Z
                ------------------------------------------------------------------------------------------
                blocks: -100
            "}))
            .stderr("")
            .success();
    }
}
