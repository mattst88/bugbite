"""Fixtures for Redmine clients."""

import pytest
from bugbite.redmine import Redmine, RedmineSync


@pytest.fixture
def client(make_client, server) -> Redmine:
    return make_client(server.url, cls=Redmine)


@pytest.fixture
def client_sync(make_client, server) -> RedmineSync:
    return make_client(server.url, cls=RedmineSync)
