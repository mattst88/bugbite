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
    params=["client_async", "client_sync"],
    ids=["async", "sync"],
)
def client(request):
    return Client(request.getfixturevalue(request.param))
