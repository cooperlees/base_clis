# base_cli Python

Example [click](https://click.palletsprojects.com/) based CLI using current Python tooling
([uv](https://docs.astral.sh/uv/), `uv_build`, mypy, ty, black).

It works both as:

- a **single file** you can copy and `uv run`, and
- a **package template** to grow a bigger CLI from.

## Run it

From this directory:

```console
uv run base-cli --help        # the [project.scripts] entry point
uv run -m base_cli --help     # as a module
```

### As a standalone uv script

`src/base_cli/main.py` carries [PEP 723](https://peps.python.org/pep-0723/) inline script
metadata (the `# /// script` block) and a `uv run --script` shebang, so the file runs on
its own with no virtualenv or install step:

```console
wget https://raw.githubusercontent.com/cooperlees/base_clis/main/py/src/base_cli/main.py
uv run --script main.py --help
# or
chmod +x main.py && ./main.py --help
```

Add dependencies to the script with `uv add --script main.py <dep>`.

## Use it as a package template

```console
cp -r py my_cli && cd my_cli
uv sync          # creates .venv with the locked runtime + dev dependencies
uv run base-cli --help
```

Then make it yours:

1. Rename the package: `name` in `pyproject.toml`, the `src/base_cli/` directory,
   the `[project.scripts]` entry and the imports in `src/tests.py` and `__main__.py`.
2. Set `version` in `pyproject.toml` and `__version__` in `main.py`.
3. Add dependencies with `uv add <dep>` and dev tools with `uv add --dev <tool>`.
4. Once the CLI spans several modules, delete the `# /// script` block and the shebang
   from `main.py`. Until then, keep the block's `dependencies` in step with
   `pyproject.toml`, because each one is only read in its own mode:

   | Run with | Reads |
   |---|---|
   | `uv run base-cli`, `uv run -m base_cli`, `uv sync` | `pyproject.toml` + `uv.lock` |
   | `uv run main.py`, `./main.py` | the `# /// script` block only |

## Develop

```console
uv run coverage run src/tests.py && uv run coverage combine && uv run coverage report
uv run mypy --strict src/
uv run ty check src/
uv run black --preview .
```

The dev tools are pinned in the `dev` dependency group (`uv.lock`), so dependabot keeps
them updated.

## License

`base_cli` is distributed under the terms of the [MIT](https://spdx.org/licenses/MIT.html) license.
