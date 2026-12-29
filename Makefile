APP=computer_mummy
CARGO=cargo
PYTHON=python
TOOLS=uv run --project tools --locked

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
	@echo "make docs web-test - build the guide and check the product site"
	@echo "make lint-actions actions-lock-verify - check GitHub Actions"
	@echo "make changelog-check - validate release configuration and notes"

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

.PHONY: docs web-test lint-actions actions-lock actions-lock-verify changelog-check

docs:
	uv run --no-project --python 3.14 --with-requirements docs/requirements.txt mkdocs build --strict

web-test:
	$(PYTHON) scripts/check_site.py

# actionlint 1.7.12 rejects GitHub's $/ same-repo syntax, so it reads a copy using ./ instead.
# Drop the sed once https://github.com/rhysd/actionlint/issues/711 ships.
lint-actions:
	@for f in .github/workflows/*.yml; do \
		sed 's#uses: \$$/#uses: ./#' "$$f" | go run github.com/rhysd/actionlint/cmd/actionlint@v1.7.12 -stdin-filename "$$f" - || exit 1; \
	done
	$(TOOLS) zizmor --offline .github/workflows

actions-lock:
	gh actions-lock --no-interactive

actions-lock-verify:
	gh actions-lock --verify

changelog-check:
	$(TOOLS) kaclm components validate
	$(TOOLS) kaclm validate
