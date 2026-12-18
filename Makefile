.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara2015 demo
serve: build
	./bin/ara2015 serve
grafico: build
	./bin/ara2015 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara2015 grafico /tmp/ara2015-grafico-check.svg
	diff assets/grafico.svg /tmp/ara2015-grafico-check.svg
	./bin/ara2015 demo > /dev/null
	./bin/ara2015 plan exemplo/items.json > /dev/null
clean:
	cargo clean
