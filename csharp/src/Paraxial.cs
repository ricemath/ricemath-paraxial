using System.Runtime.InteropServices;

namespace RiceMath.Paraxial;

/// <summary>The functions of the paraxial optics library.</summary>
public static partial class Paraxial
{
    /// <summary>Gives the version of the C library.</summary>
    public static string Version() => Marshal.PtrToStringUTF8(Native.Version()) ?? string.Empty;
}
