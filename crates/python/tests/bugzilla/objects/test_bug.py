"""Tests for the Bug class and its methods."""

from bugbite.bugzilla import Bug


async def test_eq(server, client):
    server.respond_every(200, "bugzilla/get/single-bug.json")
    (bug_a,) = await client.get(1)
    (bug_b,) = await client.get(1)
    assert bug_a is not bug_b
    assert bug_a == bug_b


async def test_attr_dict(server, client):
    server.respond_every(200, "bugzilla/get/single-bug.json")
    (orig_bug,) = await client.get(1)
    attrs = orig_bug.to_dict()
    assert attrs == {
        "id": 1,
        "alias": [
            "alias",
        ],
        "assigned_to": "assignee",
        "creator": "person",
        "creation_time": "2024-03-13T14:02:53Z",
        "last_change_time": "2024-03-15T22:31:48Z",
        "summary": "new summary",
        "status": "CONFIRMED",
        "whiteboard": "whiteboard",
        "product": "product",
        "component": "component",
        "platform": "All",
        "op_sys": "Linux",
        "priority": "High",
        "severity": "normal",
        "cc": [
            "person1",
            "person2",
        ],
        "see_also": [
            "https://github.com/radhermit/bugbite/issues/1",
            "https://github.com/radhermit/bugbite/issues/2",
        ],
        "is_cc_accessible": True,
        "creator_detail": {
            "email": "email",
            "id": 12429,
            "name": "person",
            "real_name": "A Person",
        },
        "is_open": True,
        "assigned_to_detail": {
            "email": "email",
            "id": 5643,
            "name": "person",
            "real_name": "A Person",
        },
        "classification": "Unclassified",
        "is_confirmed": True,
        "cc_detail": [
            {
                "email": "person1",
                "id": 54345,
                "name": "person1",
                "real_name": "Person 1",
            },
            {
                "email": "person2",
                "id": 54321,
                "name": "person2",
                "real_name": "Person 2",
            },
        ],
        "is_creator_accessible": True,
    }

    # from dict
    new_bug = Bug.from_dict(attrs)
    assert new_bug == orig_bug

    # from kwargs
    new_bug = Bug.from_dict(**attrs)
    assert new_bug == orig_bug

    # from dict base and kwargs overrides
    assert new_bug.id == 1
    new_bug = Bug.from_dict(attrs, id=2)
    assert new_bug.id == 2
