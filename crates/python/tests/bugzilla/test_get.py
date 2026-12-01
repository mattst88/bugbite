from pytest_httpserver import HTTPServer
import pytest

from bugbite import BugbiteError
from bugbite.bugzilla import Bugzilla, BugzillaSync


async def test_no_ids(client):
    with pytest.raises(BugbiteError, match="no IDs specified"):
        await client.get()


async def test_nonexistent_bug(server, client):
    server.respond(404, "bugzilla/errors/nonexistent-bug.json")

    with pytest.raises(BugbiteError, match="Bug #1 does not exist"):
        await client.get(1)


async def test_invalid_response(server, client):
    server.respond(200, "bugzilla/get/invalid.json")

    with pytest.raises(
        BugbiteError,
        match="failed to parse response: missing field `bugs` at line 3 column 1",
    ):
        await client.get(1)


@pytest.mark.parametrize("bug_id", [1, "1", [1], ["1"]], ids=repr)
async def test_get_single(server, client, bug_id):
    server.respond(200, "bugzilla/get/single-bug.json")
    bugs = await client.get(bug_id)
    assert len(bugs) == 1
    assert bugs[0].id == 1


@pytest.mark.parametrize("bug_id", [1, "1", [1], ["1"]], ids=repr)
def test_get_single_sync(server, client_sync, bug_id):
    server.respond(200, "bugzilla/get/single-bug.json")
    bugs = client_sync.get(bug_id)
    assert len(bugs) == 1
    assert bugs[0].id == 1


async def test_get_multiple(server, client):
    server.respond(200, "bugzilla/get/multiple-bugs.json")
    bug_ids = [12345, 23456, 34567]
    bugs = await client.get(bug_ids)
    assert [x.id for x in bugs] == bug_ids


async def test_get_multiple_sync(server, client_sync):
    server.respond(200, "bugzilla/get/multiple-bugs.json")
    bug_ids = [12345, 23456, 34567]
    bugs = client_sync.get(bug_ids)
    assert [x.id for x in bugs] == bug_ids
