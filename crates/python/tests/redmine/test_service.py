import pytest
from bugbite import BugbiteError
from bugbite.redmine import Redmine, RedmineSync


def test_invalid_url_raises():
    for cls in [Redmine, RedmineSync]:
        with pytest.raises(BugbiteError):
            cls("not-a-valid-url")
