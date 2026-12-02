async def test_get(client):
    """Get an issue."""
    (issue,) = await client.get(1)
    assert issue.id == 1
