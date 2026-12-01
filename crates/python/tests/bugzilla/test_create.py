from pytest_httpserver import HTTPServer
import pytest

from bugbite import BugbiteError
from bugbite.bugzilla import Bugzilla, BugzillaSync

REQUIRED_FIELDS = frozenset(
    [
        # with defaults
        "os",
        "platform",
        "priority",
        "severity",
        "version",
        # without defaults
        "component",
        "description",
        "product",
        "summary",
    ]
)


async def test_missing_required_fields_without_defaults(client):
    with pytest.raises(
        BugbiteError,
        match="missing required fields: component, description, product, summary",
    ):
        await client.create()


@pytest.mark.parametrize("field", REQUIRED_FIELDS)
async def test_empty_required_fields(client, field):
    kwargs = {k: "value" for k in REQUIRED_FIELDS if k != field}
    kwargs[field] = ""
    with pytest.raises(BugbiteError, match=f"missing required fields: {field}"):
        await client.create(**kwargs)
