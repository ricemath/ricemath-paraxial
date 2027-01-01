using System.Diagnostics;
using System.Globalization;
using System.Reflection;
using System.Text.RegularExpressions;
using RiceMath.Paraxial;

namespace RiceMath.Paraxial.Tests;

/// <summary>Console tests. The exit code is not zero when a check fails. No test package is used.</summary>
internal static class Program
{
    private static int failures;
    private static int checks;

    // The C functions that have no C# method, with the reason (also in csharp/README.md).
    private static readonly string[] NotCallable = ["rm_paraxial_error_kind", "rm_paraxial_error_kind_name"];

    private static void Check(bool ok, string what)
    {
        checks++;
        if (!ok)
        {
            failures++;
            Console.Error.WriteLine("FAIL: " + what);
        }
    }

    private static string Root()
    {
        string? dir = AppContext.BaseDirectory;
        while (dir != null && !File.Exists(Path.Combine(dir, "capi/include/ricemath_paraxial.h")))
        {
            dir = Path.GetDirectoryName(dir);
        }

        return dir ?? throw new InvalidOperationException("The repository root is not found.");
    }

    private static int Main(string[] args)
    {
        if (args.Length == 1 && args[0] == "loader-child")
        {
            return LoaderChild();
        }

#if !PACKAGE_TEST
        if (Environment.GetEnvironmentVariable("RICEMATH_PARAXIAL_LIB") is null)
        {
            Environment.SetEnvironmentVariable("RICEMATH_PARAXIAL_LIB",
                Path.Combine(Root(), "target/release/libricemath_paraxial_capi.so"));
        }
#endif

        Coverage();
        if (args.Length == 1 && args[0] == "coverage")
        {
            Console.WriteLine($"coverage: {checks} checks, {failures} failures");
            return failures == 0 ? 0 : 1;
        }

        Replay("tests/fixtures/values.tsv", false);
        Replay("tests/fixtures/values_f32.tsv", true);
        ModesReplay();
        Slices();
        UncertainTests.Run(Check);
        Errors();
        Threads();
        Loader();
        Console.WriteLine($"{checks} checks, {failures} failures");
        return failures == 0 ? 0 : 1;
    }

    private static string Pascal(string s) =>
        string.Concat(s.Split('_').Select(p => p.Length == 0 ? p : char.ToUpperInvariant(p[0]) + p[1..]));

    private static void Coverage()
    {
        string header = File.ReadAllText(Path.Combine(Root(), "capi/include/ricemath_paraxial.h"));
        string readme = File.ReadAllText(Path.Combine(Root(), "csharp/README.md"));
        MethodInfo[] methods = typeof(Paraxial).GetMethods(BindingFlags.Public | BindingFlags.Static);
        int seen = 0;
        foreach (Match m in Regex.Matches(header, @"^(?:int32_t|const char \*) (rm_paraxial_\w+)\(", RegexOptions.Multiline))
        {
            string c = m.Groups[1].Value;
            seen++;
            // The forms of this language come with its own task, as the README records.
            if (c.EndsWith("_ratio", StringComparison.Ordinal) || c.EndsWith("_i64", StringComparison.Ordinal))
            {
                Check(readme.Contains($"`{c}`"), $"{c} has no named reason in csharp/README.md");
                continue;
            }

            if (NotCallable.Contains(c))
            {
                Check(readme.Contains($"`{c}`"), $"{c} has no named reason in csharp/README.md");
                continue;
            }

            bool f32 = c.EndsWith("_f32", StringComparison.Ordinal);
            string name = c == "rm_paraxial_version" ? "Version" : Pascal(c["rm_paraxial_".Length..].Replace("_f32", string.Empty));
            bool found = methods.Any(x => x.Name == name && (!f32 || x.GetParameters().Any(p => IsF32(p.ParameterType))));
            Check(found, $"{c} has neither a C# method nor an entry in the list");
        }

        Check(seen >= 90, $"functions found in the header: {seen}");
    }

    private static bool IsF32(Type t) => t == typeof(float) || t.Name.EndsWith("F32", StringComparison.Ordinal)
        || (t.IsGenericType && t.GetGenericArguments()[0] is { } g && IsF32(g));

    private static double Num(string s) => s switch
    {
        "inf" or "+inf" => double.PositiveInfinity,
        "-inf" => double.NegativeInfinity,
        "nan" or "NaN" => double.NaN,
        _ => double.Parse(s, CultureInfo.InvariantCulture),
    };

    private static object Cast(double v, Type t) =>
        t == typeof(float) ? (object)(float)v : t == typeof(uint) ? (object)(uint)v : t == typeof(int) ? (object)(int)v : (object)v;

    // Build the argument list of a method from flat numbers; null when a parameter is a span.
    private static object[]? Build(MethodInfo mi, double[] nums)
    {
        var list = new List<object>();
        int i = 0;
        foreach (ParameterInfo p in mi.GetParameters())
        {
            Type t = p.ParameterType;
            if (t.IsByRefLike)
            {
                return null;
            }

            if (t.IsPrimitive)
            {
                if (i >= nums.Length)
                {
                    return null;
                }

                list.Add(Cast(nums[i++], t));
                continue;
            }

            PropertyInfo[] props = t.GetProperties();
            if (i + props.Length > nums.Length)
            {
                return null;
            }

            object?[] fields = props.Select(q => (object?)Cast(nums[i++], q.PropertyType)).ToArray();
            list.Add(Activator.CreateInstance(t, fields)!);
        }

        return i == nums.Length ? list.ToArray() : null;
    }

    private static Dictionary<string, double> Flatten(object r)
    {
        var d = new Dictionary<string, double>();
        if (r is double or float)
        {
            d["-"] = Convert.ToDouble(r, CultureInfo.InvariantCulture);
            return d;
        }

        foreach (PropertyInfo p in r.GetType().GetProperties())
        {
            d[p.Name.ToLowerInvariant()] = Convert.ToDouble(p.GetValue(r), CultureInfo.InvariantCulture);
        }

        return d;
    }

    private static MethodInfo? Find(string fn, bool f32, int count)
    {
        string name = Pascal(fn);
        foreach (MethodInfo mi in typeof(Paraxial).GetMethods(BindingFlags.Public | BindingFlags.Static).Where(x => x.Name == name))
        {
            ParameterInfo[] ps = mi.GetParameters();
            bool any = ps.Any(p => IsF32(p.ParameterType));
            bool all = ps.All(p => !IsF32(p.ParameterType) || any == f32);
            if (any == f32 && all && Build(mi, new double[count]) != null)
            {
                return mi;
            }
        }

        return null;
    }

    private static void Replay(string file, bool f32)
    {
        double eps = Math.Pow(2, f32 ? -23 : -52);
        var functions = new HashSet<string>();
        bool header = true;
        foreach (string line in File.ReadAllLines(Path.Combine(Root(), file)))
        {
            if (line.StartsWith('#') || line.Length == 0)
            {
                continue;
            }

            if (header)
            {
                header = false;
                continue;
            }

            string[] c = line.Split('\t');
            double[] nums = c[2] == "-" || c[2].Length == 0 ? [] : c[2].Split(';').Select(Num).ToArray();
            string at = $"{file} {c[0]} {c[1]} [{c[2]}]";
            functions.Add(c[0]);
            MethodInfo? mi = Find(c[0], f32, nums.Length);
            if (mi == null)
            {
                // A slice argument cannot go through reflection; Slices() covers those functions.
                Check(c[0] == "system_matrix", at + ": no method");
                continue;
            }

            object[] callArgs = Build(mi, nums)!;
            object? result = null;
            ParaxialException? error = null;
            try
            {
                result = mi.Invoke(null, callArgs);
            }
            catch (TargetInvocationException e) when (e.InnerException is ParaxialException pe)
            {
                error = pe;
            }

            if (c[3] != "-")
            {
                if (error == null)
                {
                    Check(false, at + ": expected error " + c[3]);
                }
                else if (c[3] == "NoValue")
                {
                    Check(error.Kind == ParaxialErrorKind.NoValue, at + ": expected NoValue, got " + error.Message);
                }
                else
                {
                    Check(error.Kind == ParaxialErrorKind.InvalidInput && error.Field == c[3][(c[3].IndexOf(':') + 1)..],
                        at + ": expected " + c[3] + ", got " + error.Message);
                }

                continue;
            }

            if (error != null || result == null)
            {
                Check(false, at + ": unexpected " + error?.Message);
                continue;
            }

            Dictionary<string, double> flat = Flatten(result);
            string key = c[1] == "-" ? "-" : c[1].Replace("_", string.Empty).ToLowerInvariant();
            if (!flat.TryGetValue(key, out double got))
            {
                Check(false, at + ": no field " + key);
                continue;
            }

            double o = Num(c[4]);
            double bound = double.Parse(c[7], CultureInfo.InvariantCulture) * eps * Num(c[6]);
            Check(Math.Abs(got - o) <= bound, $"{at}: got {got} oracle {o} bound {bound}");
            if (c[8] != "-")
            {
                double x = Num(c[8]);
                Check(Math.Abs(got - x) <= bound + Math.Abs(x - o), $"{at}: got {got} route X {x}");
            }
        }

        Check(functions.Count >= 25, $"{file}: functions replayed: {functions.Count}");
    }

    // Replays the rows of tests/data/modes.tsv: each part is within 256 eps times the row scale.
    private static void ModesReplay()
    {
        int rows = 0;
        foreach (string line in File.ReadLines(Path.Combine(Root(), "tests/data/modes.tsv")))
        {
            if (line.Length == 0 || line[0] == '#')
            {
                continue;
            }

            string[] f = line.Split('\t');
            double[] a = f[1].Split(';').Select(Num).ToArray();
            double wantRe = Num(f[2]), wantIm = Num(f[3]), bound = 256 * 2.220446049250313e-16 * Num(f[6]);
            double re, im = 0;
            switch (f[0])
            {
                case "hermite_gauss_amplitude":
                    (re, im) = Parts(Paraxial.HermiteGaussAmplitude((uint)a[0], (uint)a[1], a[2], a[3], a[4], a[5], a[6], a[7]));
                    break;
                case "hermite_gauss_intensity":
                    re = Paraxial.HermiteGaussIntensity((uint)a[0], (uint)a[1], a[2], a[3], a[4], a[5], a[6], a[7]);
                    break;
                case "laguerre_gauss_amplitude":
                    (re, im) = Parts(Paraxial.LaguerreGaussAmplitude((uint)a[0], (int)a[1], a[2], a[3], a[4], a[5], a[6], a[7]));
                    break;
                case "laguerre_gauss_intensity":
                    re = Paraxial.LaguerreGaussIntensity((uint)a[0], (int)a[1], a[2], a[3], a[4], a[5], a[6], a[7]);
                    break;
                case "elliptical_gauss_amplitude":
                    (re, im) = Parts(Paraxial.EllipticalGaussAmplitude(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8]));
                    break;
                default:
                    Check(false, $"modes.tsv: unknown function {f[0]}");
                    continue;
            }

            Check(Math.Abs(re - wantRe) <= bound && Math.Abs(im - wantIm) <= bound, $"modes.tsv: {line}");
            rows++;
        }

        Check(rows >= 300, $"modes.tsv rows replayed: {rows}");
        Complex c32 = Paraxial.HermiteGaussAmplitude(0u, 0u, 0.0, 0.0, 0.0, 0.001, 1e-6, 1.0);
        ComplexF32 f32 = Paraxial.HermiteGaussAmplitude(0u, 0u, 0f, 0f, 0f, 0.001f, 1e-6f, 1f);
        Check(Math.Abs(f32.Re - c32.Re) < 1e-3 * c32.Re && f32.Im == 0f, "modes: the f32 form is the f64 value");
        Check(Throws(() => Paraxial.HermiteGaussAmplitude(0u, 0u, 0.0, 0.0, 0.0, -1.0, 1e-6, 1.0)) != null, "modes: a negative waist throws");
    }

    private static (double, double) Parts(Complex c) => (c.Re, c.Im);

    private static void Slices()
    {
        RayMatrix lens = Paraxial.ThinLens(0.1);
        RayMatrix gap = Paraxial.Propagation(0.2);
        RayMatrix both = Paraxial.SystemMatrix([gap, lens]);
        RayMatrix composed = Paraxial.Compose(lens, gap);
        Check(Math.Abs(both.A - composed.A) < 1e-12 && Math.Abs(both.C - composed.C) < 1e-9, "SystemMatrix equals Compose");
        RayMatrixF32 both32 = Paraxial.SystemMatrix([Paraxial.Propagation(0.2f), Paraxial.ThinLens(0.1f)]);
        Check(Math.Abs(both32.A - composed.A) < 1e-4, "SystemMatrix float equals double");
        SeidelSums s = Paraxial.SystemSeidel([0.02, -0.02], [1.0, 1.5, 1.0], [0.01], new Ray(0.0, 0.1), new Ray(0.05, 0.0));
        SeidelSums one = Paraxial.SurfaceSeidel(0.02, 1.0, 1.5, new Ray(0.0, 0.1), new Ray(0.05, 0.0));
        Check(double.IsFinite(s.Spherical) && double.IsFinite(one.Spherical), "SystemSeidel and SurfaceSeidel give numbers");
        ParaxialException? e = Throws(() => Paraxial.SystemMatrix(ReadOnlySpan<RayMatrix>.Empty));
        Check(e != null, "an empty slice is rejected");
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

    private static void Errors()
    {
        ParaxialException? nan = Throws(() => Paraxial.Propagation(double.NaN));
        Check(nan is { Kind: ParaxialErrorKind.InvalidInput, Field: "distance" }, "NaN distance: " + nan?.Message);
        Check(nan != null && nan.ArgumentPosition == 0 && nan.Reason.Length > 0 && nan.Function == "Propagation", "error fields");
        ParaxialException? zero = Throws(() => Paraxial.ThinLensImage(0.1, 0.1));
        Check(zero?.Kind == ParaxialErrorKind.NoValue, "object in the focal plane: " + zero?.Message);
        ParaxialException? f = Throws(() => Paraxial.ThinLens(0.0f));
        Check(f != null, "float form rejects 0");
        Check(Paraxial.Version().Length > 0, "version");
        Check(Paraxial.ThinLens(0.1).C == -10.0, "the process goes on after an error");
    }

    private static void Threads()
    {
        double want = Paraxial.ThinLensImage(0.1, 0.3).Distance;
        int bad = 0;
        Thread[] ts = Enumerable.Range(0, 4).Select(_ => new Thread(() =>
        {
            for (int k = 0; k < 2000; k++)
            {
                if (Paraxial.ThinLensImage(0.1, 0.3).Distance != want || Throws(() => Paraxial.Propagation(double.NaN)) == null)
                {
                    Interlocked.Increment(ref bad);
                }
            }
        })).ToArray();
        foreach (Thread t in ts)
        {
            t.Start();
        }

        foreach (Thread t in ts)
        {
            t.Join();
        }

        Check(bad == 0, $"4 threads: {bad} wrong results");
    }

    private static int LoaderChild()
    {
        try
        {
            _ = Paraxial.Version();
            return 1;
        }
        catch (DllNotFoundException e)
        {
            return e.Message.Contains("RICEMATH_PARAXIAL_LIB") && e.Message.Contains("libricemath_paraxial_capi") ? 0 : 2;
        }
    }

    private static void Loader()
    {
        var info = new ProcessStartInfo(Environment.ProcessPath!)
        {
            RedirectStandardError = true,
            RedirectStandardOutput = true,
        };
        info.ArgumentList.Add(typeof(Program).Assembly.Location);
        info.ArgumentList.Add("loader-child");
        info.Environment["RICEMATH_PARAXIAL_LIB"] = "/nonexistent/libricemath_paraxial_capi.so";
        using Process p = Process.Start(info)!;
        p.StandardOutput.ReadToEnd();
        p.StandardError.ReadToEnd();
        p.WaitForExit();
        Check(p.ExitCode == 0, $"a bad path names the variable and the file (exit code {p.ExitCode})");
    }
}
