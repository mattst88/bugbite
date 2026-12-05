"""Constants for the Bugzilla tests."""

REQUIRED_FIELDS_WITH_DEFAULTS = [
    "os",
    "platform",
    "priority",
    "severity",
    "version",
]

REQUIRED_FIELDS_WITHOUT_DEFAULTS = {
    "component": "TestComponent",
    "description": "description",
    "product": "TestProduct",
    "summary": "summary",
}

REQUIRED_FIELDS = REQUIRED_FIELDS_WITH_DEFAULTS + list(REQUIRED_FIELDS_WITHOUT_DEFAULTS)
