import pytest
from bugbite.bugzilla import Bugzilla, BugzillaSync


@pytest.fixture
def client(server) -> Bugzilla:
    return Bugzilla(server.url)


@pytest.fixture
def client_sync(server) -> BugzillaSync:
    return BugzillaSync(server.url)
