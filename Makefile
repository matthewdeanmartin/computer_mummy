APP=computer_mummy
CARGO=cargo
PYTHON=python

.PHONY: help run full refresh json build release test check install-bashrc clean math-pdf view-math

help:
	@echo "make run      - check live free space"
	@echo "make full     - run the detailed report"
	@echo "make refresh  - probe hardware and Windows wear counters"
	@echo "make json     - print JSON output"
	@echo "make build    - debug build"
	@echo "make release  - release build"
	@echo "make test     - run tests"
	@echo "make check    - fmt + test + cargo check"
	@echo "make math-pdf - rebuild docs/math.tex and docs/math.pdf"
	@echo "make view-math - open docs/math.pdf"
	@echo "make install-bashrc - install the daily report from Git Bash"
	@echo "make clean    - remove target artifacts"

run:
	$(CARGO) run --quiet

full:
	$(CARGO) run --quiet -- --full

refresh:
	$(CARGO) run --quiet -- --refresh

json:
	$(CARGO) run --quiet -- --json

build:
	$(CARGO) build

release:
	$(CARGO) build --release

test:
	$(CARGO) test --quiet

check:
	$(CARGO) fmt --check
	$(CARGO) test --quiet
	$(CARGO) check --quiet

install-bashrc: release
	bash scripts/install-bashrc.sh

math-pdf:
	$(PYTHON) scripts/math_docs.py build

view-math:
	$(PYTHON) scripts/math_docs.py view

clean:
	$(CARGO) clean
