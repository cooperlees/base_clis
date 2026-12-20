#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = [
#     "click>=8.5",
# ]
# ///

# pyre-strict

import asyncio
import logging
import sys
from typing import Any

import click

__version__ = "0.6.9"
LOG: logging.Logger = logging.getLogger(__name__)


def _handle_debug(
    ctx: click.Context | None,
    param: click.Parameter | None,
    debug: bool | int | str,
) -> bool | int | str:
    """Turn on debugging if asked otherwise INFO default"""
    log_level = logging.DEBUG if debug else logging.INFO
    logging.basicConfig(
        format="[%(asctime)s] %(levelname)s: %(message)s (%(filename)s:%(lineno)d)",
        level=log_level,
    )
    return debug


async def async_main(debug: bool) -> int:
    return 0


@click.command(context_settings={"help_option_names": ["-h", "--help"]})
@click.option(
    "--debug",
    is_flag=True,
    callback=_handle_debug,
    show_default=True,
    help="Turn on debug logging",
)
@click.version_option(__version__, "-V", "--version")
@click.pass_context
def main(ctx: click.Context, /, **kwargs: Any) -> None:
    LOG.debug(f"Starting {sys.argv[0]}")
    ctx.exit(asyncio.run(async_main(**kwargs)))


if __name__ == "__main__":  # pragma: no cover
    main()
