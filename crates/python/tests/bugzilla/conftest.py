import pytest
from bugbite.bugzilla import Bugzilla, BugzillaSync


@pytest.fixture
def make_client():
    def _make_client(base, **kwargs):
        return Bugzilla(base, **kwargs)

    return _make_client


@pytest.fixture
def client(make_client, server) -> Bugzilla:
    return make_client(server.url)


@pytest.fixture
def client_with_auth(make_client, server) -> Bugzilla:
    return make_client(server.url, user="user", password="password")


@pytest.fixture
def client_sync(server) -> BugzillaSync:
    return BugzillaSync(server.url)
