using System.Collections.Concurrent;
using System.Runtime.InteropServices;

namespace RiceMath.Paraxial;

/// <summary>Calls the _propagate functions of the C library. It does no mathematics.</summary>
internal static unsafe class Propagator
{
    private const int OutSize = 24;
    private static readonly ConcurrentDictionary<string, IntPtr> Exports = new();

    private static IntPtr Export(string name) => Exports.GetOrAdd(name, static n =>
        NativeLibrary.GetExport(NativeLibrary.Load(Native.Lib, typeof(Native).Assembly, null), n));

    private static ParaxialException Bad(string function, string field, string reason) =>
        ParaxialException.Make(function, ParaxialErrorKind.InvalidInput, field, reason);

    internal static Propagated Run(string function, string pascal, string[] inputs, string[] outputs, bool separate,
        ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation, params int[] extra)
    {
        int n = inputs.Length;
        int m = outputs.Length;
        if (values.Length != n || stdDevs.Length != n)
        {
            throw Bad(pascal, "values", $"{pascal} takes {n} values and {n} standard deviations");
        }

        double[]? flat = null;
        if (correlation != null)
        {
            if (correlation.GetLength(0) != n || correlation.GetLength(1) != n)
            {
                throw Bad(pascal, "correlation", $"the matrix must be {n} by {n}");
            }

            flat = new double[n * n];
            for (int i = 0; i < n; i++)
            {
                for (int j = 0; j < n; j++)
                {
                    flat[(i * n) + j] = correlation[i, j];
                }
            }
        }

        byte[] outBytes = new byte[OutSize * m];
        double[] grad = new double[m * n];
        ErrorDetail detail = default;
        IntPtr fn = Export("rm_paraxial_" + function + "_propagate");
        int code;
        fixed (double* pv = values)
        fixed (double* ps = stdDevs)
        fixed (double* pc = flat)
        fixed (byte* po = outBytes)
        fixed (double* pg = grad)
        {
            double* corr = flat == null ? null : pc;
            if (separate)
            {
                code = ((delegate* unmanaged[Cdecl]<double*, double*, double*, byte*, byte*, double*, ErrorDetail*, int>)fn)(
                    pv, ps, corr, po, po + OutSize, pg, &detail);
            }
            else
            {
                code = extra.Length switch
                {
                    0 => ((delegate* unmanaged[Cdecl]<double*, double*, double*, byte*, double*, ErrorDetail*, int>)fn)(
                        pv, ps, corr, po, pg, &detail),
                    1 => ((delegate* unmanaged[Cdecl]<double*, double*, double*, int, byte*, double*, ErrorDetail*, int>)fn)(
                        pv, ps, corr, extra[0], po, pg, &detail),
                    _ => ((delegate* unmanaged[Cdecl]<double*, double*, double*, int, int, byte*, double*, ErrorDetail*, int>)fn)(
                        pv, ps, corr, extra[0], extra[1], po, pg, &detail),
                };
            }
        }

        if (code != 0)
        {
            throw ParaxialException.From(pascal, code, detail);
        }

        double[] v = new double[m];
        double[] s = new double[m];
        int[] notes = new int[m];
        double[,] g = new double[m, n];
        for (int i = 0; i < m; i++)
        {
            v[i] = BitConverter.ToDouble(outBytes, OutSize * i);
            s[i] = BitConverter.ToDouble(outBytes, (OutSize * i) + 8);
            notes[i] = BitConverter.ToInt32(outBytes, (OutSize * i) + 16);
            for (int j = 0; j < n; j++)
            {
                g[i, j] = grad[(i * n) + j];
            }
        }

        return new Propagated(outputs, inputs, v, s, g, notes);
    }
}
