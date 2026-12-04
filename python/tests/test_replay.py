# Copyright (c) 2026 Kevin J. Rice
"""Replay every available fixture call with Rust transport bits and error fields."""


def test_fixture_rows_replay() -> None:
    """Given Rust rows, when replayed through Python, then preserve bits and errors."""
    rows, _ = replay_rows()
    differences = [difference for row in rows if (difference := compare_call(row))]
    assert not differences, "\n".join(differences[:10])


def test_every_function_covered() -> None:
    """Given the stream, when counted, then cover every function and match END."""
    rows, count = replay_rows()
    assert len(rows) == count
    assert {row.name for row in rows} == set(FUNCTIONS)
