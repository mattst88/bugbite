import pytest
from bugbite.redmine import Redmine

BASE = "http://127.0.0.1:8080/"
USER = "bugbite@bugbite.test"
PASSWORD = "bugbite"


@pytest.fixture
def client(make_client) -> Redmine:
    return make_client(BASE, cls=Redmine, user=USER, password=PASSWORD)
