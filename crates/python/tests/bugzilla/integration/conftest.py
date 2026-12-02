import pytest
from bugbite.service.bugzilla import Bugzilla

BASE = "http://127.0.0.1:8080/"
USER = "bugbite@bugbite.test"
PASSWORD = "bugbite"


@pytest.fixture
def make_client():
    def _make_client(user=USER, password=PASSWORD):
        return Bugzilla(BASE, user=user, password=password)

    return _make_client


@pytest.fixture
def client(make_client):
    return make_client()
