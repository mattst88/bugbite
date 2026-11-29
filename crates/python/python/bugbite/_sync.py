import asyncio
import concurrent.futures
import functools
import inspect
import threading
from typing import Any, Callable, TypeVar

T = TypeVar("T")

_loop: asyncio.AbstractEventLoop | None = None
_loop_lock = threading.Lock()


def _get_loop() -> asyncio.AbstractEventLoop:
    global _loop
    if _loop is None:
        with _loop_lock:
            if _loop is None:
                loop = asyncio.new_event_loop()
                thread = threading.Thread(
                    target=loop.run_forever,
                    name="bugbite-sync-loop",
                    daemon=True,
                )
                thread.start()
                _loop = loop
    return _loop


def _wrap_async_method(async_fn: Callable[..., Any]) -> Callable[..., Any]:
    @functools.wraps(async_fn)
    def sync_wrapper(self: Any, *args: Any, **kwargs: Any) -> Any:
        loop = _get_loop()
        done: concurrent.futures.Future[Any] = concurrent.futures.Future()

        def _invoke() -> None:
            try:
                # Runs on the background loop thread so `future_into_py` sees a running loop
                result = async_fn(self._async, *args, **kwargs)
            except BaseException as exc:
                done.set_exception(exc)
                return

            if inspect.isawaitable(result):
                task = asyncio.ensure_future(result, loop=loop)
                task.add_done_callback(
                    lambda t: done.set_exception(t.exception())
                    if t.exception() is not None
                    else done.set_result(t.result())
                )
            else:
                done.set_result(result)

        loop.call_soon_threadsafe(_invoke)
        return done.result()

    return sync_wrapper


def _make_sync(async_cls: type) -> Callable[[type[T]], type[T]]:
    """Populate a synchronous wrapper class from a Rust `Async*` class."""

    def decorator(sync_cls: type[T]) -> type[T]:
        for name, attr in async_cls.__dict__.items():
            if not name.startswith("_") and callable(attr):
                setattr(sync_cls, name, _wrap_async_method(attr))
        return sync_cls

    return decorator
