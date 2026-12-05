"""Fixtures for Redmine clients."""

import pytest
from bugbite.redmine import Redmine, RedmineSync

from ..client import Client


@pytest.fixture
def client_async(make_client, server) -> Redmine:
    return make_client(server.url, cls=Redmine)


@pytest.fixture
def client_sync(make_client, server) -> RedmineSync:
    return make_client(server.url, cls=RedmineSync)


@pytest.fixture(
    params=[("client_async", True), ("client_sync", False)],
    ids=["async", "sync"],
)
def client(request):
    fixture_name, is_async = request.param
    return Client(request.getfixturevalue(fixture_name), is_async=is_async)
