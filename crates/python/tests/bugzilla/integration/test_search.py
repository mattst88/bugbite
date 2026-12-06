"""Integration tests for the Bugzilla client create method."""

from ..constants import REQUIRED_FIELDS_WITHOUT_DEFAULTS


async def test_iterator(client, random_string):
    """Test both async and sync search iteration."""
    kwargs = REQUIRED_FIELDS_WITHOUT_DEFAULTS.copy()

    # create bugs
    summary1 = random_string()
    kwargs["summary"] = summary1
    id1 = await client.create(**kwargs)
    summary2 = random_string()
    kwargs["summary"] = summary2
    id2 = await client.create(**kwargs)

    # async iteration
    bugs = client.search(summary=summary1)
    (bug,) = [bug async for bug in bugs]
    assert bug.id == id1
    assert bug.summary == summary1

    # sync iteration
    bugs = client.search(summary=summary2)
    (bug,) = list(bugs)
    assert bug.id == id2
    assert bug.summary == summary2

    # mixed iteration on the same stream
    bugs = client.search(id=[id1, id2])
    bug1 = await anext(bugs)
    bug2 = next(bugs)
    assert [bug1.id, bug2.id] == [id1, id2]
    assert [bug1.summary, bug2.summary] == [summary1, summary2]
    assert list(bugs) == []
