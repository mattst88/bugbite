"""Fixtures for Bugzilla clients."""

import pytest
from bugbite.bugzilla import Bugzilla, BugzillaSync

from ..client import Client


@pytest.fixture
def client_async(make_client, server) -> Bugzilla:
    return make_client(server.url, cls=Bugzilla)


@pytest.fixture
def client_async_with_auth(make_client, server) -> Bugzilla:
    return make_client(server.url, cls=Bugzilla, user="user", password="password")


@pytest.fixture
def client_sync(make_client, server) -> BugzillaSync:
    return make_client(server.url, cls=BugzillaSync)


@pytest.fixture
def client_sync_with_auth(make_client, server) -> BugzillaSync:
    return make_client(server.url, cls=BugzillaSync, user="user", password="password")


@pytest.fixture(
    params=[("client_async", True), ("client_sync", False)],
    ids=["async", "sync"],
)
def client(request):
    fixture_name, is_async = request.param
    return Client(request.getfixturevalue(fixture_name), is_async=is_async)


@pytest.fixture(
    params=[("client_async_with_auth", True), ("client_sync_with_auth", False)],
    ids=["async", "sync"],
)
def client_with_auth(request):
    fixture_name, is_async = request.param
    return Client(request.getfixturevalue(fixture_name), is_async=is_async)
