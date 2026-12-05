"""Integration tests for the Bugzilla client version method."""


async def test_version(client):
    version = await client.version()
    assert version == "5.2+"
