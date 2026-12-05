"""Integration tests for the Bugzilla client create method."""


async def test_create_bug(client):
    """Create a bug."""
    kwargs = {
        "summary": "summary",
        "component": "TestComponent",
        "product": "TestProduct",
        "description": "description",
    }

    # create bug
    bug_id = await client.create(**kwargs)
    assert isinstance(bug_id, int)
    assert bug_id > 0

    # request created bug and verify fields
    (bug,) = await client.get(bug_id, comments=True)
    assert bug.id == bug_id
    for field, value in kwargs.items():
        assert getattr(bug, field) == value
