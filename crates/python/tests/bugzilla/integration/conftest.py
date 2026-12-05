"""Fixtures for Bugzilla clients targeting a docker instance."""

import pytest
from bugbite.bugzilla import Bugzilla

BASE = "http://127.0.0.1:8080/"
USER = "bugbite@bugbite.test"
PASSWORD = "bugbite"


@pytest.fixture
def client(make_client) -> Bugzilla:
    return make_client(BASE, cls=Bugzilla, user=USER, password=PASSWORD)
