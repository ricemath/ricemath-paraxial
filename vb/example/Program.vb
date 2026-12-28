Imports System.Globalization
Imports RiceMath.Paraxial

Module Example
    Sub Main()
        Dim inv As CultureInfo = CultureInfo.InvariantCulture

        ' A beam with q parameter i metres goes through a lens with focal length 0.1 metres.
        Dim lens As New RayMatrix(1.0, 0.0, -10.0, 1.0)
        Dim q As Complex = Paraxial.TransformQ(lens, New Complex(0.0, 1.0))
        Console.WriteLine(String.Format(inv, "TransformQ: {0:G10} {1:G10}", q.Re, q.Im))

        ' A gap that is not a number is not valid. The call throws an exception.
        Try
            Paraxial.Propagation(Double.NaN)
        Catch e As ParaxialException
            Console.WriteLine("kind: " & e.Kind.ToString())
            Console.WriteLine("field: " & e.Field & "; reason: " & e.Reason)
            Console.WriteLine("position: " & e.ArgumentPosition.ToString())
            Console.WriteLine("error: " & e.Message)
        End Try

        ' A focal length and a distance with a standard deviation give an image with a standard deviation.
        Dim r As Propagated = Paraxial.ThinLensImage(New Measured(0.1, 0.001), New Measured(0.2, 0.002))
        Console.WriteLine(String.Format(inv, "distance: {0:G6} +- {1:G3}", r.ValueOf("distance"), r.StdDevOf("distance")))
        Console.WriteLine("warnings: [" & String.Join("; ", r.Warnings) & "]")
    End Sub
End Module
