"""Tests for service config."""

import pytest
from bugbite.config import Config


@pytest.mark.parametrize(
    "name, cfg",
    [pytest.param(name, cfg, id=name) for name, cfg in Config()],
)
def test_service_creation(name, cfg):
    config = Config()
    client = config.service(name)
    assert client.kind == cfg.kind
