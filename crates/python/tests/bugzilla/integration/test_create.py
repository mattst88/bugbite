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
    (bug,) = await client.get(bug_id)
    assert bug.id == bug_id
    assert bug.summary == kwargs["summary"]
    assert bug.component == kwargs["component"]
    assert bug.product == kwargs["product"]
    assert bug.description == kwargs["description"]
