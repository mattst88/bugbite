import pytest
from bugbite.redmine import Redmine, RedmineSync


@pytest.fixture
def client(server) -> Redmine:
    return Redmine(server.url)


@pytest.fixture
def client_sync(server) -> RedmineSync:
    return RedmineSync(server.url)
