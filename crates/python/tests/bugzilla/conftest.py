"""Fixtures for Bugzilla clients."""

import pytest
from bugbite.bugzilla import Bugzilla, BugzillaSync


@pytest.fixture
def client(make_client, server) -> Bugzilla:
    return make_client(server.url, cls=Bugzilla)


@pytest.fixture
def client_with_auth(make_client, server) -> Bugzilla:
    return make_client(server.url, cls=Bugzilla, user="user", password="password")


@pytest.fixture
def client_sync(make_client, server) -> BugzillaSync:
    return make_client(server.url, cls=BugzillaSync)


@pytest.fixture
def client_sync_with_auth(make_client, server) -> BugzillaSync:
    return make_client(server.url, cls=BugzillaSync, user="user", password="password")
