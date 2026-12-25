using System.Globalization;
using RiceMath.Paraxial;

namespace RiceMath.Paraxial.Tests;

/// <summary>Console checks for the overloads that take <see cref="Measured"/>.</summary>
internal static class UncertainTests
{
    private static string Root()
    {
        string? dir = AppContext.BaseDirectory;
        while (dir != null && !File.Exists(Path.Combine(dir, "capi/include/ricemath_paraxial.h")))
        {
            dir = Path.GetDirectoryName(dir);
        }

        return dir ?? throw new InvalidOperationException("The repository root is not found.");
    }

    private static ParaxialException? Throws(Action a)
    {
        try
        {
            a();
        }
        catch (ParaxialException e)
        {
            return e;
        }

        return null;
    }

    /// <summary>Runs every check. The caller counts the failures.</summary>
    internal static void Run(Action<bool, string> check)
    {
        Plain(check);
        Basics(check);
        Errors(check);
        Reference(check);
        Readme(check);
    }

    // Plain calls with double and float arguments compile without a cast: no overload is ambiguous.
    private static void Plain(Action<bool, string> check)
    {
        Image d = Paraxial.ThinLensImage(0.1, 0.3);
        ImageF32 f = Paraxial.ThinLensImage(0.1f, 0.3f);
        RayMatrix m = Paraxial.ThinLens(0.5);
        RayMatrixF32 mf = Paraxial.ThinLens(0.5f);
        double r = Paraxial.RayleighRange(1e-3, 1e-6, 1.0);
        float rf = Paraxial.RayleighRange(1e-3f, 1e-6f, 1.0f);
        check(Math.Abs(d.Distance - 0.15) < 1e-12 && Math.Abs(f.Distance - 0.15f) < 1e-6f, "plain ThinLensImage");
        check(m.C == -2.0 && mf.C == -2.0f, "plain ThinLens");
        check(Math.Abs(r - Math.PI) < 1e-9 && Math.Abs(rf - MathF.PI) < 1e-5f, "plain RayleighRange");
    }

    private static void Basics(Action<bool, string> check)
    {
        Propagated p = Paraxial.ThinLensImage(new Measured(0.1, 0.001), new Measured(0.3, 0.002));
        Image plain = Paraxial.ThinLensImage(0.1, 0.3);
        check(BitConverter.DoubleToInt64Bits(p.ValueOf("distance")) == BitConverter.DoubleToInt64Bits(plain.Distance),
            "the uncertain value has the bits of the plain value");
        check(p.StdDevOf("distance") > 0 && p.Warnings.Count == 0, "std_dev is positive and there is no warning");
        Propagated e = Paraxial.ThinLensImage(Measured.Exact(0.1), Measured.Exact(0.3));
        check(e.StdDevOf("magnification") == 0.0, "exact inputs give std_dev 0");
        double[,] g = p.Gradient;
        check(g.GetLength(0) == 2 && g.GetLength(1) == 2, "the gradient is output by input");
        Propagated q = ParaxialUncertain.ThinLensImagePropagate([0.1, 0.3], [0.001, 0.002], new double[,] { { 1, 0.5 }, { 0.5, 1 } });
        check(Math.Abs(q.StdDevOf("distance") - p.StdDevOf("distance")) > 0, "a correlation changes the std_dev");

        // near_limit: the nominal value is inside the range but nominal + 2 std_dev leaves it.
        Propagated n = Paraxial.RayleighRange(new Measured(1e-3, 0), new Measured(1e-6, 0), new Measured(1.0, 0.6));
        check(n.Warnings.Any(w => w.StartsWith("near_limit", StringComparison.Ordinal) && w.Contains("index", StringComparison.Ordinal)),
            "near_limit names the input: " + string.Join("|", n.Warnings));
        check(n.ToString().Contains("near_limit", StringComparison.Ordinal), "ToString shows the warning");
        check(n.IsAvailable(), "a near_limit result is available");
    }

    private static void Errors(Action<bool, string> check)
    {
        foreach (double bad in new[] { -1.0, double.PositiveInfinity, double.NaN })
        {
            ParaxialException? e = Throws(() => _ = new Measured(1.0, bad));
            check(e is { Kind: ParaxialErrorKind.InvalidStdDev, Field: "std_dev" }, $"std_dev {bad} is an error");
        }

        ParaxialException? o = Throws(() => Paraxial.RayleighRange(new Measured(-1.0, 0), Measured.Exact(1e-6), Measured.Exact(1.0)));
        check(o is { Kind: ParaxialErrorKind.InvalidInput }, "a nominal value outside the range is an error");
        ParaxialException? w = Throws(() => ParaxialUncertain.ThinLensImagePropagate([0.1], [0.0], null));
        check(w is { Field: "values" }, "wrong input count is an error");
        ParaxialException? c = Throws(() => ParaxialUncertain.ThinLensImagePropagate([0.1, 0.3], [0.0, 0.0], new double[,] { { 1 } }));
        check(c is { Field: "correlation" }, "wrong correlation size is an error");
        ParaxialException? nm = Throws(() => _ = Paraxial.ThinLensImage(Measured.Exact(0.1), Measured.Exact(0.3)).ValueOf("nothing"));
        check(nm is { Kind: ParaxialErrorKind.InvalidInput }, "an unknown output name is an error");
    }

    private static double[] Numbers(string s) => s.Split(';').Select(x => double.Parse(x, CultureInfo.InvariantCulture)).ToArray();

    // Replays tests/data/uncertain_reference.tsv: each gradient agrees at the relative tolerance 1e-9.
    private static void Reference(Action<bool, string> check)
    {
        int rows = 0;
        foreach (string line in File.ReadAllLines(Path.Combine(Root(), "tests/data/uncertain_reference.tsv")))
        {
            if (line.Length == 0)
            {
                continue;
            }

            string[] f = line.Split('\t');
            double[] x = Numbers(f[2]);
            double[] want = Numbers(f[3]);
            Propagated p = UncertainCalls.Call(f[0], x, new double[x.Length], null, 3);
            int o = p.Outputs.ToList().IndexOf(f[1].Replace("spot_", "mirror_", StringComparison.Ordinal));
            if (o < 0)
            {
                o = p.Outputs.ToList().IndexOf("value");
            }

            if (o < 0 || want.Length != x.Length)
            {
                check(false, $"{f[0]} {f[1]}: outputs {string.Join(',', p.Outputs)}, {want.Length} derivatives for {x.Length} inputs");
                continue;
            }

            double[,] g = p.Gradient;
            double scale = want.Max(Math.Abs);
            for (int j = 0; j < want.Length; j++)
            {
                double bound = 1e-9 * Math.Max(Math.Abs(want[j]), want[j] == 0.0 ? scale : 0.0);
                check(Math.Abs(g[o, j] - want[j]) <= bound, $"{f[0]} {f[1]} input {j}: {g[o, j]} against {want[j]}");
            }

            rows++;
        }

        check(rows >= 42, "rows replayed: " + rows);
    }

    // The example of the section "Numbers with an uncertainty" in csharp/README.md. Keep the two equal.
    internal static List<string> Example()
    {
        List<string> o = [];
        Image plain = Paraxial.ThinLensImage(0.1, 0.2);
        Propagated r = Paraxial.ThinLensImage(new Measured(0.1, 0.001), new Measured(0.2, 0.002));
        o.Add(FormattableString.Invariant($"plain distance: {plain.Distance:G6}"));
        o.Add(FormattableString.Invariant($"uncertain distance: {r.ValueOf("distance"):G6} +- {r.StdDevOf("distance"):G3}"));
        o.Add($"same bits: {BitConverter.DoubleToInt64Bits(plain.Distance) == BitConverter.DoubleToInt64Bits(r.ValueOf("distance"))}");
        Propagated e = Paraxial.ThinLensImage(Measured.Exact(0.1), new Measured(0.2, 0.002));
        o.Add(FormattableString.Invariant($"exact focal length: {e.StdDevOf("distance"):G3}"));
        double[,] correlation = { { 1.0, 0.5 }, { 0.5, 1.0 } };
        Propagated c = ParaxialUncertain.ThinLensImagePropagate([0.1, 0.2], [0.001, 0.002], correlation);
        o.Add(FormattableString.Invariant($"correlated: {c.StdDevOf("distance"):G3}"));
        Propagated n = Paraxial.RayleighRange(Measured.Exact(1e-3), Measured.Exact(1e-6), new Measured(1.0, 0.6));
        o.Add($"warnings: [{string.Join("; ", n.Warnings)}], available: {n.IsAvailable()}");
        return o;
    }

    private static void Readme(Action<bool, string> check)
    {
        string text = File.ReadAllText(Path.Combine(Root(), "csharp/README.md"));
        int start = text.IndexOf("## Numbers with an uncertainty", StringComparison.Ordinal);
        check(start > 0, "README has the uncertainty section");
        if (start < 0)
        {
            return;
        }

        string section = text[start..];
        int fence = section.IndexOf("```text\n", StringComparison.Ordinal);
        check(fence > 0, "README has the output block");
        string shown = section[(fence + 8)..];
        shown = shown[..shown.IndexOf("```", StringComparison.Ordinal)].TrimEnd('\n');
        check(shown == string.Join("\n", Example()), "the README output equals the run:\n" + string.Join("\n", Example()));
        foreach (string needle in new[] { "Paraxial.ThinLensImage(0.1, 0.2)", "new Measured(0.1, 0.001)", "Measured.Exact(0.1)", "ThinLensImagePropagate([0.1, 0.2], [0.001, 0.002], correlation)", "Plain calls do not change" })
        {
            check(section.Contains(needle, StringComparison.Ordinal), "README section has " + needle);
        }
    }
}
