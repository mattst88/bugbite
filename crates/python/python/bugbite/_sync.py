"""Helpers for generating synchronous client wrappers from async PyO3 classes."""

import asyncio
import concurrent.futures
import functools
import inspect
import threading
from collections.abc import Callable
from typing import Any

_loop: asyncio.AbstractEventLoop | None = None
_loop_lock = threading.Lock()


def _get_loop() -> asyncio.AbstractEventLoop:
    """Return the shared background event loop, starting its daemon thread lazily."""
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


def _run_on_loop(fn: Callable[..., Any], *args: Any, **kwargs: Any) -> Any:
    """Invoke `fn` inside the background event loop thread and block until resolved."""
    loop = _get_loop()
    done: concurrent.futures.Future[Any] = concurrent.futures.Future()

    def _invoke() -> None:
        try:
            result = fn(*args, **kwargs)
        except BaseException as exc:  # noqa: BLE001
            done.set_exception(exc)
            return

        if inspect.isawaitable(result):
            task = asyncio.ensure_future(result, loop=loop)
            task.add_done_callback(
                lambda t: (
                    done.set_exception(t.exception())
                    if t.exception() is not None
                    else done.set_result(t.result())
                )
            )
        else:
            done.set_result(result)

    loop.call_soon_threadsafe(_invoke)
    return done.result()


def _wrap_async_method(async_fn: Callable[..., Any]) -> Callable[..., Any]:
    """Wrap an async instance method to execute synchronously via `self._async`."""

    @functools.wraps(async_fn)
    def sync_wrapper(self: Any, *args: Any, **kwargs: Any) -> Any:
        return _run_on_loop(async_fn, self._async, *args, **kwargs)

    return sync_wrapper


def _wrap_static(async_fn: Callable[..., Any]) -> Callable[..., Any]:
    """Wrap an async static method to execute synchronously on the background loop."""

    @functools.wraps(async_fn)
    def sync_wrapper(*args: Any, **kwargs: Any) -> Any:
        return _run_on_loop(async_fn, *args, **kwargs)

    return sync_wrapper


def _wrap_class(async_fn: Callable[..., Any], async_cls: type) -> Callable[..., Any]:
    """Wrap an async class method, forwarding `async_cls` as the target class."""

    @functools.wraps(async_fn)
    def sync_wrapper(cls: type, *args: Any, **kwargs: Any) -> Any:
        return _run_on_loop(async_fn, async_cls, *args, **kwargs)

    return sync_wrapper


def _wrap_property(descriptor: Any) -> property:
    """Proxy a property or PyO3 getset descriptor onto `self._async`."""

    def fget(self: Any) -> Any:
        return descriptor.__get__(self._async, type(self._async))

    fset = None
    if getattr(descriptor, "__set__", None) is not None:

        def fset(self: Any, value: Any) -> None:
            descriptor.__set__(self._async, value)

    return property(fget, fset, doc=getattr(descriptor, "__doc__", None))


def make_sync[T](async_cls: type) -> Callable[[type[T]], type[T]]:
    """Populate a synchronous wrapper class from an async Rust class.

    Forwards public methods, static methods, class methods, properties, and async
    context manager protocols (`__aenter__`/`__aexit__`) to `self._async`.
    """

    def decorator(sync_cls: type[T]) -> type[T]:
        for name, attr in async_cls.__dict__.items():
            if name.startswith("_"):
                continue
            if isinstance(attr, staticmethod):
                setattr(sync_cls, name, staticmethod(_wrap_static(attr.__func__)))
            elif isinstance(attr, classmethod):
                setattr(
                    sync_cls, name, classmethod(_wrap_class(attr.__func__, async_cls))
                )
            elif callable(attr):
                setattr(sync_cls, name, _wrap_async_method(attr))
            elif hasattr(attr, "__get__"):
                setattr(sync_cls, name, _wrap_property(attr))

        if "__aenter__" in async_cls.__dict__ and "__aexit__" in async_cls.__dict__:
            sync_cls.__enter__ = _wrap_async_method(async_cls.__dict__["__aenter__"])
            sync_cls.__exit__ = _wrap_async_method(async_cls.__dict__["__aexit__"])

        return sync_cls

    return decorator
