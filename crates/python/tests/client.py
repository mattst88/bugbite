import asyncio


class Client:
    """Adapter that exposes both sync and async clients through an async interface."""

    def __init__(self, client, *, is_async: bool):
        self._client = client
        self._is_async = is_async

    def __getattr__(self, name):
        """Delegate attribute access, running sync callables off the event loop."""
        attr = getattr(self._client, name)
        if not callable(attr):
            return attr

        if self._is_async:
            return attr

        async def _sync_call(*args, **kwargs):
            return await asyncio.to_thread(attr, *args, **kwargs)

        return _sync_call
