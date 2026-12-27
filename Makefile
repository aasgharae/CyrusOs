SHELL := /usr/bin/env bash

.PHONY: help validate build run clean

help:
	@printf '%s\n' 'Cyrus OS developer targets:' \
	  '  make validate  Validate repository structure and shell scripts' \
	  '  make build     Build Umbriel, then the Fedora-based raw disk image' \
	  '  make run       Boot the image in QEMU through mkosi' \
	  '  make clean     Remove mkosi build/output artifacts'

validate:
	python3 scripts/validate_repo.py
	@find scripts -type f -name '*.sh' -print0 | xargs -0 -r -n1 bash -n

build:
	./scripts/build-umbriel-container.sh
	mkosi build

run:
	mkosi vm

clean:
	mkosi clean
	rm -rf mkosi.output .build
