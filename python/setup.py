# Copyright (c) 2026 Kevin J. Rice
"""Build a platform wheel of pyrmparaxial that holds the C library of ``capi/``.

The metadata is in ``pyproject.toml``. This file adds the release cargo build of the C library
and marks the wheel as platform specific (``py3-none-<platform>``, never ``-any``).
"""

import os
import shutil
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.bdist_wheel import bdist_wheel
from setuptools.command.build_py import build_py

BUILD_ARGUMENTS = ("build", "--release", "--locked", "-p", "ricemath-paraxial-capi")
ROOT = Path(__file__).resolve().parent.parent
LIBRARY = {
    "darwin": "libricemath_paraxial_capi.dylib",
    "win32": "ricemath_paraxial_capi.dll",
}.get(sys.platform, "libricemath_paraxial_capi.so")


def release_folder() -> Path:
    """Return the cargo release folder, with ``CARGO_BUILD_TARGET`` and ``CARGO_TARGET_DIR``."""
    target_dir = Path(os.environ.get("CARGO_TARGET_DIR") or ROOT / "target")
    triple = os.environ.get("CARGO_BUILD_TARGET")
    return target_dir / triple / "release" if triple else target_dir / "release"


class BuildPyWithLibrary(build_py):
    """Build the C library with cargo and copy it into ``pyrmparaxial/_lib/``."""

    def run(self) -> None:
        """Run the normal build, then the cargo build and the library copy."""
        super().run()
        cargo = shutil.which("cargo")
        if cargo is None:
            msg = "cargo is required to build the pyrmparaxial wheel"
            raise RuntimeError(msg)
        # The manifest of the repository root selects the workspace and its target folder.
        manifest = str(ROOT / "Cargo.toml")
        self.spawn(
            [cargo, *BUILD_ARGUMENTS, "--manifest-path", manifest],
        )
        source = release_folder() / LIBRARY
        if not source.is_file():
            msg = f"the cargo build did not make {source}"
            raise FileNotFoundError(msg)
        destination = Path(self.build_lib) / "pyrmparaxial" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, destination / LIBRARY)


class PlatformWheel(bdist_wheel):
    """Tag the wheel ``py3-none-<platform>``: no Python ABI, one native library."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag and drop the interpreter and ABI tags."""
        if not self.distribution.has_ext_modules():
            msg = "the pyrmparaxial wheel must be platform specific"
            raise RuntimeError(msg)
        return ("py3", "none", super().get_tag()[2])


class BinaryDistribution(Distribution):
    """A distribution with a native library, so the wheel is never ``-any``."""

    def has_ext_modules(self) -> bool:
        """Report a native part."""
        return True


# Keep build output out of python/: it goes to the cargo target folder of the repository.
BUILD = ROOT / "target" / "python-build"
BUILD.mkdir(parents=True, exist_ok=True)
# pyproject.toml names the licence files; they are kept once, in the repository root.
for licence in ("LICENSE-MIT", "LICENSE-APACHE"):
    shutil.copy2(ROOT / licence, Path(__file__).resolve().parent / licence)
setup(
    distclass=BinaryDistribution,
    options={"build": {"build_base": str(BUILD)}, "egg_info": {"egg_base": str(BUILD)}},
    cmdclass={"build_py": BuildPyWithLibrary, "bdist_wheel": PlatformWheel},
)
