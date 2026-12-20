# base_cli Python

Kick exmaple project using latest python stuffs to make a click based CLI.

You more just want to wget / cp the file into your project and the pyproject.toml as a starting point.

## Installation

It will depend on your python if it needs to be a bunch of single files or modules in directory.

```console
wget https://raw.githubusercontent.com/cooperlees/base_clis/main/py/src/base_cli/main.py [-O main.py]
wget https://raw.githubusercontent.com/cooperlees/base_clis/main/py/pyproject.toml
wget https://raw.githubusercontent.com/cooperlees/base_clis/main/py/src/tests.py
```

## Running as a uv script

`main.py` carries [PEP 723](https://peps.python.org/pep-0723/) inline script metadata
listing its dependencies, so [uv](https://docs.astral.sh/uv/) can run it as a standalone
script with no virtualenv or install step:

```console
uv run --script main.py --help
# or, thanks to the `uv run --script` shebang
chmod +x main.py && ./main.py --help
```

When adding dependencies keep the `# /// script` block in sync with `pyproject.toml`
(`uv add --script main.py <dep>` edits the block for you).

## License

`base_cli` is distributed under the terms of the [MIT](https://spdx.org/licenses/MIT.html) license.
