from bugbite._bugbite.bugzilla import Bugzilla
from bugbite._sync import make_sync


@make_sync(Bugzilla)
class BugzillaSync:
    def __init__(self, base: str, **kwargs):
        self._async = Bugzilla(base, **kwargs)
