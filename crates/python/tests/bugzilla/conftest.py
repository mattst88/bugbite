import re
from pathlib import Path

import pytest
from bugbite.bugzilla import Bugzilla, BugzillaSync
from pytest_httpserver import HTTPServer


class MockServer:
    def __init__(self, httpserver: HTTPServer, testdata_dir: Path) -> None:
        self._httpserver = httpserver
        self._testdata_dir = testdata_dir

    @property
    def url(self) -> str:
        return self._httpserver.url_for("/")

    def respond_one(
        self, status: int, path_or_data: str, target: str = "^/rest/.*"
    ) -> None:
        """Response to one request for a given target."""
        path = self._testdata_dir / path_or_data
        if path.exists():
            payload = path.read_text()
        else:
            payload = path_or_data

        self._httpserver.expect_oneshot_request(re.compile(target)).respond_with_data(
            payload,
            status=status,
            content_type="application/json",
        )


@pytest.fixture
def server(httpserver: HTTPServer, testdata_dir: Path) -> MockServer:
    return MockServer(httpserver, testdata_dir)


@pytest.fixture
def client(server: MockServer) -> Bugzilla:
    return Bugzilla(server.url)


@pytest.fixture
def client_sync(server: MockServer) -> BugzillaSync:
    return BugzillaSync(server.url)
