"""Tests for synchronous and asynchronous Redmine client creation."""

import pytest
from bugbite import BugbiteError
from bugbite.redmine import Redmine, RedmineSync


def test_invalid_url_raises():
    for cls in [Redmine, RedmineSync]:
        with pytest.raises(BugbiteError):
            cls("not-a-valid-url")


async def test_conversion(server):
    """Test converting between async and sync clients."""
    server.respond_every(200, "redmine/get/single.json")

    async_client = Redmine(server.url)
    (issue1,) = await async_client.get(1)
    converted_sync = async_client.to_sync()
    assert not converted_sync.is_async
    (issue2,) = converted_sync.get(1)

    sync_client = RedmineSync(server.url)
    (issue3,) = sync_client.get(1)
    converted_async = sync_client.to_async()
    assert converted_async.is_async
    (issue4,) = await converted_async.get(1)

    assert issue1 == issue2 == issue3 == issue4
