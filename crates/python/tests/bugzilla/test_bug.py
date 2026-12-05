"""Tests for the Bug class and its methods."""


async def test_bug_eq(server, client):
    server.respond_every(200, "bugzilla/get/single-bug.json")
    (bug_a,) = await client.get(1)
    (bug_b,) = await client.get(1)
    assert bug_a is not bug_b
    assert bug_a == bug_b
