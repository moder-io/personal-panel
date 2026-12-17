.PHONY: check check-web check-native
check: check-web
	$(MAKE) check-native

check-web:
	npm run build

check-native:
	cargo fmt --check
	cargo clippy --locked --all-targets -- -D warnings
	cargo test --locked
