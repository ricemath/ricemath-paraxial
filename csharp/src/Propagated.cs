using System.Text;

namespace RiceMath.Paraxial;

/// <summary>
/// The result of a call with numbers that have an uncertainty: each output with its standard deviation,
/// the gradient and the warnings. The gradient has one row for each output and one column for each input.
/// </summary>
public sealed class Propagated
{
    private const int NearLimit = 1;
    private const int Unavailable = 2;
    private readonly double[] values;
    private readonly double[] stdDevs;
    private readonly int[] notes;
    private readonly double[,] gradient;

    internal Propagated(string[] outputs, string[] inputs, double[] values, double[] stdDevs, double[,] gradient, int[] notes)
    {
        Outputs = outputs;
        Inputs = inputs;
        this.values = values;
        this.stdDevs = stdDevs;
        this.gradient = gradient;
        this.notes = notes;
    }

    /// <summary>The names of the outputs.</summary>
    public IReadOnlyList<string> Outputs { get; }

    /// <summary>The names of the inputs, in the order of the plain call.</summary>
    public IReadOnlyList<string> Inputs { get; }

    /// <summary>The partial derivatives, output by input. The value is a copy.</summary>
    public double[,] Gradient => (double[,])gradient.Clone();

    /// <summary>The value of the first output.</summary>
    /// <exception cref="ParaxialException">The output is unavailable.</exception>
    public double Value => ReadValue(0);

    /// <summary>The standard deviation of the first output.</summary>
    /// <exception cref="ParaxialException">The output is unavailable.</exception>
    public double StdDev => ReadStdDev(0);

    /// <summary>The first output as a <see cref="Measured"/>.</summary>
    public Measured Measured => new(Value, StdDev);

    /// <summary>The warnings of the call, each one with the kind and the input, without repeats.</summary>
    public IReadOnlyList<string> Warnings
    {
        get
        {
            List<string> found = [];
            for (int i = 0; i < notes.Length; i++)
            {
                int kind = notes[i] & 255;
                int input = (notes[i] >> 8) - 1;
                if (kind == 0)
                {
                    continue;
                }

                string where = input >= 0 && input < Inputs.Count ? "input " + Inputs[input] : "an input";
                string text = kind == NearLimit ? "near_limit: " + where : "unavailable: output " + Outputs[i] + ", jump at " + where;
                if (!found.Contains(text))
                {
                    found.Add(text);
                }
            }

            return found;
        }
    }

    /// <summary>Tells if an output has a value.</summary>
    /// <param name="i">The position of the output.</param>
    public bool IsAvailable(int i) => (notes[i] & 255) != Unavailable;

    /// <summary>Tells if an output has a value.</summary>
    /// <param name="name">The name of the output.</param>
    public bool IsAvailable(string name) => IsAvailable(Index(name));

    /// <summary>Tells if the first output has a value.</summary>
    public bool IsAvailable() => IsAvailable(0);

    /// <summary>Gives the value of an output.</summary>
    /// <param name="i">The position of the output.</param>
    /// <exception cref="ParaxialException">The output is unavailable.</exception>
    public double ValueOf(int i) => ReadValue(i);

    /// <summary>Gives the value of an output.</summary>
    /// <param name="name">The name of the output.</param>
    /// <exception cref="ParaxialException">The output is unavailable.</exception>
    public double ValueOf(string name) => ReadValue(Index(name));

    /// <summary>Gives the standard deviation of an output.</summary>
    /// <param name="i">The position of the output.</param>
    /// <exception cref="ParaxialException">The output is unavailable.</exception>
    public double StdDevOf(int i) => ReadStdDev(i);

    /// <summary>Gives the standard deviation of an output.</summary>
    /// <param name="name">The name of the output.</param>
    /// <exception cref="ParaxialException">The output is unavailable.</exception>
    public double StdDevOf(string name) => ReadStdDev(Index(name));

    /// <summary>Gives an output as a <see cref="Measured"/>.</summary>
    /// <param name="name">The name of the output.</param>
    /// <exception cref="ParaxialException">The output is unavailable.</exception>
    public Measured MeasuredOf(string name) => new(ValueOf(name), StdDevOf(name));

    /// <inheritdoc />
    public override string ToString()
    {
        StringBuilder b = new("Propagated[");
        for (int i = 0; i < values.Length; i++)
        {
            b.Append(i == 0 ? string.Empty : ", ").Append(Outputs[i]).Append('=');
            b.Append(IsAvailable(i) ? FormattableString.Invariant($"{values[i]:R} +/- {stdDevs[i]:R}") : "unavailable");
        }

        return b.Append(", warnings=[").Append(string.Join("; ", Warnings)).Append("]]").ToString();
    }

    private int Index(string name)
    {
        for (int i = 0; i < Outputs.Count; i++)
        {
            if (Outputs[i] == name)
            {
                return i;
            }
        }

        throw ParaxialException.Make("Propagated", ParaxialErrorKind.InvalidInput, name, "no such output");
    }

    private void Check(int i)
    {
        if (!IsAvailable(i))
        {
            throw ParaxialException.Make("Propagated", ParaxialErrorKind.UnavailableOutput, Outputs[i],
                "the output is unavailable: " + string.Join("; ", Warnings));
        }
    }

    private double ReadValue(int i)
    {
        Check(i);
        return values[i];
    }

    private double ReadStdDev(int i)
    {
        Check(i);
        return stdDevs[i];
    }
}
