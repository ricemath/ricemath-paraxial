# Copyright (c) 2026 Kevin J. Rice
"""The error of a missing native library; it needs no native library to import."""


class LibraryNotFoundError(OSError):
    """The selected shared library could not be loaded."""
