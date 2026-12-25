using System.Text;

namespace RiceMath.Paraxial;

/// <summary>The kind of an error of the library.</summary>
public enum ParaxialErrorKind
{
    /// <summary>An input is not allowed. The field name tells which.</summary>
    InvalidInput = 1,

    /// <summary>The inputs are allowed but no value exists, for example an image at infinity.</summary>
    NoValue = 2,

    /// <summary>The C library got a null pointer.</summary>
    NullPointer = 3,

    /// <summary>The C library stopped on an internal fault.</summary>
    Panic = 4,

    /// <summary>The kind is not known to this version of the package.</summary>
    UnknownError = 5,

    /// <summary>A standard deviation is negative, infinite or NaN. The field name is std_dev.</summary>
    InvalidStdDev = 6,

    /// <summary>The output of a call with uncertainty is unavailable because of a jump. The reason says where.</summary>
    UnavailableOutput = 7,
}

/// <summary>The one exception of the package. It has the error kind and the detail of the C library.</summary>
public sealed class ParaxialException : Exception
{
    private ParaxialException(string function, ParaxialErrorKind kind, int? position, string field, string reason,
        ulong? expected, ulong? found, ulong? index, double? expectedValue, double? foundValue)
        : base(Describe(function, kind, field, reason))
    {
        Function = function;
        Kind = kind;
        ArgumentPosition = position;
        Field = field;
        Reason = reason;
        Expected = expected;
        Found = found;
        Index = index;
        ExpectedValue = expectedValue;
        FoundValue = foundValue;
    }

    /// <summary>The method that failed.</summary>
    public string Function { get; }

    /// <summary>The error kind.</summary>
    public ParaxialErrorKind Kind { get; }

    /// <summary>The zero-based position of the argument at fault, or null.</summary>
    public int? ArgumentPosition { get; }

    /// <summary>The name of the input at fault; empty when there is none.</summary>
    public string Field { get; }

    /// <summary>The explanation of the C library.</summary>
    public string Reason { get; }

    /// <summary>The expected whole number, or null.</summary>
    public ulong? Expected { get; }

    /// <summary>The whole number found, or null.</summary>
    public ulong? Found { get; }

    /// <summary>The index of the element at fault, or null.</summary>
    public ulong? Index { get; }

    /// <summary>The expected floating value, or null.</summary>
    public double? ExpectedValue { get; }

    /// <summary>The floating value found, or null.</summary>
    public double? FoundValue { get; }

    internal static ParaxialException Make(string function, ParaxialErrorKind kind, string field, string reason) =>
        new(function, kind, null, field, reason, null, null, null, null, null);

    internal static ParaxialException From(string function, int code, in ErrorDetail d)
    {
        int raw = Native.ErrorKind(code);
        ParaxialErrorKind kind = raw is >= 1 and <= 5 ? (ParaxialErrorKind)raw : ParaxialErrorKind.UnknownError;
        int high = code >> 8;
        int? position = high > 0 ? high - 1 : null;
        Field32 field = d.Field;
        Reason128 reason = d.Reason;
        return new ParaxialException(
            function,
            kind,
            position,
            Text(field),
            Text(reason),
            (d.Set & 1) != 0 ? d.Expected : null,
            (d.Set & 2) != 0 ? d.Found : null,
            (d.Set & 4) != 0 ? d.Index : null,
            (d.Set & 8) != 0 ? d.ExpectedValue : null,
            (d.Set & 16) != 0 ? d.FoundValue : null);
    }

    private static string Text(ReadOnlySpan<byte> bytes)
    {
        int end = bytes.IndexOf((byte)0);
        return Encoding.UTF8.GetString(end < 0 ? bytes : bytes[..end]);
    }

    private static string Describe(string function, ParaxialErrorKind kind, string field, string reason)
    {
        string where = field.Length > 0 ? $" {field}:" : ":";
        return $"{function}: {kind}{where} {reason}";
    }
}
