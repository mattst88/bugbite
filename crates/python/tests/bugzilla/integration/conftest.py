import pytest

BASE = "http://127.0.0.1:8080/"
USER = "bugbite@bugbite.test"
PASSWORD = "bugbite"


@pytest.fixture
def client(make_client):
    return make_client(BASE, user=USER, password=PASSWORD)
