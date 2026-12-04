import pytest
from bugbite import BugbiteError


async def test_no_ids(client):
    with pytest.raises(BugbiteError, match="no IDs specified"):
        await client.update()


async def test_no_changes(server, client):
    with pytest.raises(BugbiteError, match="no parameters specified"):
        await client.update(1)


async def test_authentication_required(server, client):
    with pytest.raises(BugbiteError, match="authentication required"):
        await client.update(1, comment="comment")


async def test_no_changes(server, client_with_auth):
    server.respond_one(200, "bugzilla/update/no-changes.json")
    (change,) = await client_with_auth.update(1, os="os")
    assert change.id == 1
    assert change.comment is None
    assert change.changes == {}
    assert not change
