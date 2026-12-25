namespace RiceMath.Paraxial;

/// <summary>A number with the standard uncertainty of its value, in the unit of the value.</summary>
/// <param name="Value">The value.</param>
/// <param name="StdDev">The standard deviation: finite and not negative. For a temperature it is a difference.</param>
public readonly record struct Measured(double Value, double StdDev)
{
    /// <summary>The standard deviation. Setting it checks it.</summary>
    /// <exception cref="ParaxialException">The value is negative, infinite or NaN.</exception>
    public double StdDev { get; init; } = Check(StdDev);

    /// <summary>Gives a value with no uncertainty.</summary>
    /// <param name="x">The value.</param>
    /// <returns>The value with a standard deviation of 0.</returns>
    public static Measured Exact(double x) => new(x, 0.0);

    private static double Check(double stdDev)
    {
        if (double.IsNaN(stdDev) || double.IsInfinity(stdDev) || stdDev < 0)
        {
            throw ParaxialException.Make("Measured", ParaxialErrorKind.InvalidStdDev, "std_dev",
                "std_dev must be finite and not negative");
        }

        return stdDev;
    }
}
