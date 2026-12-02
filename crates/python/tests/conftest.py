from pathlib import Path

import pytest

INTEGRATION_MARKERS = {
    "bugzilla": "integration tests requiring a running Bugzilla container",
}


def pytest_configure(config):
    for name, description in INTEGRATION_MARKERS.items():
        config.addinivalue_line("markers", f"{name}: {description}")


def pytest_collection_modifyitems(config, items):
    markexpr = config.getoption("-m", default="")

    for item in items:
        # Auto-apply integration markers based on path segments (e.g. tests/integration/bugzilla/)
        parts = set(Path(item.fspath).parts)
        if "integration" in parts:
            for name in INTEGRATION_MARKERS:
                if name in parts:
                    item.add_marker(getattr(pytest.mark, name))

        # Skip any integration-marked test unless its marker was explicitly passed via -m
        for name in INTEGRATION_MARKERS:
            if item.get_closest_marker(name) is not None and name not in markexpr:
                item.add_marker(
                    pytest.mark.skip(reason=f"need -m {name} option to run")
                )
                break


@pytest.fixture(scope="session")
def repo_root() -> Path:
    return Path(__file__).resolve().parent.parent


@pytest.fixture(scope="session")
def testdata_dir(repo_root: Path) -> Path:
    return repo_root / "testdata"
