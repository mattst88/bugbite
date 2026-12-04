from bugbite._bugbite.redmine import Redmine
from bugbite._sync import make_sync


@make_sync(Redmine)
class RedmineSync:
    def __init__(self, base: str, **kwargs):
        self._async = Redmine(base, **kwargs)
