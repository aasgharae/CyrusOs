# Tests

Validation is split into:
- repository / configuration checks;
- image build checks;
- boot tests in QEMU with UEFI firmware;
- hardware smoke tests;
- desktop protocol / interaction tests;
- application compatibility tests.

A green structural CI job is not evidence that an image builds or boots. Record those results separately.
