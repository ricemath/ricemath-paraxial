#pragma warning disable CS0649
using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.Paraxial;

[InlineArray(32)]
internal struct Field32
{
    private byte element;
}

[InlineArray(128)]
internal struct Reason128
{
    private byte element;
}

/// <summary>The C error detail of the library, as the C header lays it out.</summary>
internal struct ErrorDetail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public Field32 Field;
    public Reason128 Reason;
}

internal static partial class Native
{
    internal const string Lib = "ricemath_paraxial_capi";
    internal const string Variable = "RICEMATH_PARAXIAL_LIB";

    static Native()
    {
        NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, Resolve);
    }

    /// <summary>The file name of the C library on this system.</summary>
    internal static string FileName =>
        OperatingSystem.IsWindows() ? Lib + ".dll"
        : OperatingSystem.IsMacOS() ? "lib" + Lib + ".dylib"
        : "lib" + Lib + ".so";

    /// <summary>The handle of the C library, found in the same way as for a plain call.</summary>
    internal static IntPtr Handle() => Resolve(Lib, typeof(Native).Assembly, null);

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Lib)
        {
            return IntPtr.Zero;
        }

        string? file = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(file))
        {
            if (NativeLibrary.TryLoad(file, out IntPtr handle))
            {
                return handle;
            }

            throw new DllNotFoundException(
                $"The file named by {Variable} cannot be loaded: {file}. The expected file name is {FileName}.");
        }

        string[] folders =
        [
            Path.Combine(AppContext.BaseDirectory, "runtimes", RuntimeInformation.RuntimeIdentifier, "native"),
            Path.Combine(AppContext.BaseDirectory, "runtimes", OsRid(), "native"),
            AppContext.BaseDirectory,
        ];
        foreach (string folder in folders)
        {
            if (NativeLibrary.TryLoad(Path.Combine(folder, FileName), out IntPtr handle))
            {
                return handle;
            }
        }

        if (NativeLibrary.TryLoad(FileName, assembly, path, out IntPtr system))
        {
            return system;
        }

        throw new DllNotFoundException(
            $"The C library is not found. Set the environment variable {Variable} to the full path of the file {FileName}.");
    }

    private static string OsRid()
    {
        string arch = RuntimeInformation.ProcessArchitecture == Architecture.Arm64 ? "arm64" : "x64";
        string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        return os + "-" + arch;
    }

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_error_kind")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int ErrorKind(int code);

    [LibraryImport(Lib, EntryPoint = "rm_paraxial_version")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial IntPtr Version();
}
