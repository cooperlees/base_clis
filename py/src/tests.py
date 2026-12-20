#!/usr/bin/env python3

import asyncio
import unittest

from click.testing import CliRunner

from base_cli.main import __version__, _handle_debug, async_main, main


class TestCLI(unittest.TestCase):
    def test_async_main(self) -> None:
        self.assertEqual(0, asyncio.run(async_main(True)))

    def test_debug_output(self) -> None:
        self.assertTrue(_handle_debug(None, None, True))

    def test_main(self) -> None:
        runner = CliRunner()
        for args in ([], ["--debug"]):
            result = runner.invoke(main, args)
            self.assertEqual(0, result.exit_code, result.output)

    def test_help(self) -> None:
        runner = CliRunner()
        result = runner.invoke(main, ["--help"])
        self.assertEqual(0, result.exit_code)
        self.assertIn("--debug", result.output)

    def test_version(self) -> None:
        runner = CliRunner()
        for flag in ("-V", "--version"):
            result = runner.invoke(main, [flag])
            self.assertEqual(0, result.exit_code)
            self.assertIn(__version__, result.output)


if __name__ == "__main__":  # pragma: no cover
    unittest.main()
