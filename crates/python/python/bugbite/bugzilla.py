from bugbite._bugbite.bugzilla import Bugzilla, Bug, Comment
from bugbite._sync import _make_sync


@_make_sync(Bugzilla)
class BugzillaSync:
    def __init__(self, base: str) -> None:
        self._async = Bugzilla(base)
