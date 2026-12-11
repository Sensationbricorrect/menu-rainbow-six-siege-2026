.PHONY: test run install

install:
	pip install -e .

test:
	PYTHONPATH=src python -m unittest discover -s tests -v

run:
	python -m menu_rainbow_six_siege_2026 --list
# zuzk-fb59
