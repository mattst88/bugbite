"""Tests for the Bugzilla client update method."""

from datetime import datetime

import pytest
from bugbite import BugbiteError
from bugbite.bugzilla import FieldChange


async def test_no_ids(client):
    with pytest.raises(BugbiteError, match="no IDs specified"):
        await client.update()


async def test_no_parameters(server, client):
    with pytest.raises(BugbiteError, match="no parameters specified"):
        await client.update(1)


async def test_authentication_required(server, client):
    with pytest.raises(BugbiteError, match="authentication required"):
        await client.update(1, comment="comment")


async def test_no_changes(server, client_with_auth):
    server.respond_one(200, "bugzilla/update/no-changes.json")
    (change,) = await client_with_auth.update(1, os="os")
    assert change.id == 1
    assert change.updated == datetime.fromisoformat("2024-08-19T10:49:01Z")
    assert change.comment is None
    assert change.changes == {}
    assert not change


async def test_change(server, client_with_auth):
    server.respond_one(200, "bugzilla/update/summary.json")
    (change,) = await client_with_auth.update(1, summary="new summary")
    assert change.id == 123
    assert change.updated == datetime.fromisoformat("2024-08-19T10:49:01Z")
    assert change.comment is None
    assert change.changes == {
        "summary": FieldChange(added=["new summary"], removed=["old summary"]),
    }
    assert change


def test_change_sync(server, client_sync_with_auth):
    server.respond_one(200, "bugzilla/update/summary.json")
    (change,) = client_sync_with_auth.update(1, summary="new summary")
    assert change.id == 123
    assert change.updated == datetime.fromisoformat("2024-08-19T10:49:01Z")
    assert change.comment is None
    assert change.changes == {
        "summary": FieldChange(added=["new summary"], removed=["old summary"]),
    }
    assert change
