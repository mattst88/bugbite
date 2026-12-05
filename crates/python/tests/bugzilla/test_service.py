"""Tests for synchronous and asynchronous Bugzilla client creation."""

import pytest
from bugbite import BugbiteError
from bugbite.bugzilla import Bugzilla, BugzillaSync


def test_invalid_url_raises():
    for cls in [Bugzilla, BugzillaSync]:
        with pytest.raises(BugbiteError):
            cls("not-a-valid-url")
