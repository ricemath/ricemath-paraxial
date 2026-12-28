Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.Paraxial

' Console tests of the Visual Basic calls. The exit code is not zero when a check fails.
' No test package is used. Each test calls one function of one form of the C# class.
Module Tests
    Private failures As Integer
    Private checks As Integer

    Private Sub Check(ok As Boolean, what As String)
        checks += 1
        If Not ok Then
            failures += 1
            Console.Error.WriteLine("FAIL: " & what)
        End If
    End Sub

    Private Function Root() As String
        Dim dir As String = AppContext.BaseDirectory
        While dir IsNot Nothing AndAlso Not File.Exists(Path.Combine(dir, "capi/include/ricemath_paraxial.h"))
            dir = Path.GetDirectoryName(dir)
        End While
        If dir Is Nothing Then Throw New InvalidOperationException("The repository root is not found.")
        Return dir
    End Function

    Private Function Num(s As String) As Double
        Select Case s
            Case "inf", "+inf" : Return Double.PositiveInfinity
            Case "-inf" : Return Double.NegativeInfinity
            Case "nan", "NaN" : Return Double.NaN
            Case Else : Return Double.Parse(s, CultureInfo.InvariantCulture)
        End Select
    End Function

    ' The rows of a data file of the C# tests: function, variant, args, error, oracle, ..., scale, k, ...
    Private Function Rows(dataFile As String, fn As String) As List(Of String())
        Dim result As New List(Of String())
        Dim header As Boolean = True
        For Each line As String In File.ReadAllLines(Path.Combine(Root(), dataFile))
            If line.Length = 0 OrElse line(0) = "#"c Then Continue For
            If header Then
                header = False
                Continue For
            End If
            Dim c As String() = line.Split(ControlChars.Tab)
            If c(0) = fn Then result.Add(c)
        Next
        Return result
    End Function

    Private Function Bound(c As String(), eps As Double) As Double
        Return Double.Parse(c(7), CultureInfo.InvariantCulture) * eps * Num(c(6))
    End Function

    Private Function Args(c As String()) As Double()
        Return c(2).Split(";"c).Select(AddressOf Num).ToArray()
    End Function

    ' Numbers only: Double in, Double out.
    Private Sub TestNumbers()
        Dim n As Integer = 0
        For Each c As String() In Rows("tests/fixtures/values.tsv", "rayleigh_range")
            Dim a As Double() = Args(c)
            If c(3) <> "-" Then Continue For
            Dim got As Double = Paraxial.RayleighRange(a(0), a(1), a(2))
            Check(Math.Abs(got - Num(c(4))) <= Bound(c, Math.Pow(2, -52)), "RayleighRange " & c(2))
            n += 1
        Next
        Check(n >= 3, "RayleighRange rows replayed: " & n)
    End Sub

    ' Single: the Single form of the same function.
    Private Sub TestSingle()
        Dim n As Integer = 0
        For Each c As String() In Rows("tests/fixtures/values_f32.tsv", "rayleigh_range")
            If c(3) <> "-" Then Continue For
            Dim a As Double() = Args(c)
            Dim got As Single = Paraxial.RayleighRange(CSng(a(0)), CSng(a(1)), CSng(a(2)))
            Check(Math.Abs(CDbl(got) - Num(c(4))) <= Bound(c, Math.Pow(2, -23)), "RayleighRange Single " & c(2))
            n += 1
        Next
        Check(n >= 3, "RayleighRange Single rows replayed: " & n)
    End Sub

    ' Array: SystemMatrix takes a list of matrices. It equals Compose; Compose rows are replayed in C#.
    Private Sub TestArray()
        Dim lens As RayMatrix = Paraxial.ThinLens(0.1)
        Dim gap As RayMatrix = Paraxial.Propagation(0.2)
        Dim both As RayMatrix = Paraxial.SystemMatrix(New RayMatrix() {gap, lens})
        Dim composed As RayMatrix = Paraxial.Compose(lens, gap)
        Check(Math.Abs(both.A - composed.A) < 1.0E-12 AndAlso Math.Abs(both.B - composed.B) < 1.0E-12 AndAlso
              Math.Abs(both.C - composed.C) < 1.0E-9 AndAlso Math.Abs(both.D - composed.D) < 1.0E-12, "SystemMatrix equals Compose")
        Dim threw As Boolean = False
        Try
            Paraxial.SystemMatrix(ReadOnlySpan(Of RayMatrix).Empty)
        Catch e As ParaxialException
            threw = True
        End Try
        Check(threw, "SystemMatrix of an empty list throws")
    End Sub

    ' Structure: Image has Distance and Magnification.
    Private Sub TestStructure()
        Dim n As Integer = 0
        For Each c As String() In Rows("tests/fixtures/values.tsv", "thin_lens_image")
            If c(3) <> "-" Then Continue For
            Dim a As Double() = Args(c)
            Dim image As Image = Paraxial.ThinLensImage(a(0), a(1))
            Dim got As Double = If(c(1) = "distance", image.Distance, image.Magnification)
            Check(c(1) = "distance" OrElse c(1) = "magnification", "ThinLensImage variant " & c(1))
            Check(Math.Abs(got - Num(c(4))) <= Bound(c, Math.Pow(2, -52)), "ThinLensImage " & c(1) & " " & c(2))
            n += 1
        Next
        Check(n >= 2, "ThinLensImage rows replayed: " & n)
    End Sub

    ' Measured number with a standard deviation: the value is the plain value.
    Private Sub TestMeasured()
        Dim plain As Image = Paraxial.ThinLensImage(0.1, 0.2)
        Dim r As Propagated = Paraxial.ThinLensImage(New Measured(0.1, 0.001), New Measured(0.2, 0.002))
        Check(r.ValueOf("distance") = plain.Distance, "Measured: the value is the plain value")
        Check(Math.Abs(r.StdDevOf("distance") - 0.00447) < 0.00001, "Measured: standard deviation " & r.StdDevOf("distance"))
        Dim e As Propagated = Paraxial.ThinLensImage(Measured.Exact(0.1), New Measured(0.2, 0.002))
        Check(Math.Abs(e.StdDevOf("distance") - 0.002) < 1.0E-9, "Measured: exact focal length")
        Dim bad As Boolean = False
        Try
            Paraxial.ThinLensImage(New Measured(0.1, -1.0), New Measured(0.2, 0.002))
        Catch ex As ParaxialException
            bad = ex.Kind = ParaxialErrorKind.InvalidStdDev AndAlso ex.Field = "std_dev"
        End Try
        Check(bad, "Measured: a negative standard deviation throws InvalidStdDev with the field std_dev")
    End Sub

    ' A rejected input: the exception has the kind and the field. The error rows of the data file give both.
    Private Sub TestRejected()
        Dim n As Integer = 0
        For Each c As String() In Rows("tests/fixtures/values.tsv", "propagation")
            If c(3) = "-" Then Continue For
            Dim a As Double() = Args(c)
            Dim caught As ParaxialException = Nothing
            Try
                Paraxial.Propagation(a(0))
            Catch e As ParaxialException
                caught = e
            End Try
            Check(caught IsNot Nothing, "Propagation " & c(2) & ": no exception")
            If caught IsNot Nothing Then
                Check(caught.Kind = ParaxialErrorKind.InvalidInput, "Propagation " & c(2) & ": kind " & caught.Kind.ToString())
                Check(caught.Field = c(3).Substring(c(3).IndexOf(":"c) + 1), "Propagation " & c(2) & ": field " & caught.Field)
            End If
            n += 1
        Next
        Check(n >= 3, "Propagation error rows replayed: " & n)
    End Sub

    ' Each function name on the page exists in the assembly.
    Private Sub TestPage()
        Dim page As String = File.ReadAllText(Path.Combine(Root(), "vb/README.md"))
        Dim names As New HashSet(Of String)(
            GetType(Paraxial).GetMethods(BindingFlags.Public Or BindingFlags.Static).Concat(GetType(ParaxialUncertain).GetMethods(BindingFlags.Public Or BindingFlags.Static)).Select(Function(m) m.Name))
        Dim seen As Integer = 0
        For Each m As Match In Regex.Matches(page, "^### `(\w+)`", RegexOptions.Multiline)
            seen += 1
            Check(names.Contains(m.Groups(1).Value), "the page names " & m.Groups(1).Value & ", the assembly has no such method")
        Next
        Check(seen >= 40, "functions named on the page: " & seen)
    End Sub

    Function Main() As Integer
        If Environment.GetEnvironmentVariable("RICEMATH_PARAXIAL_LIB") Is Nothing Then
            Environment.SetEnvironmentVariable("RICEMATH_PARAXIAL_LIB", Path.Combine(Root(), "target/release/libricemath_paraxial_capi.so"))
        End If
        TestNumbers()
        TestSingle()
        TestArray()
        TestStructure()
        TestMeasured()
        TestRejected()
        TestPage()
        Console.WriteLine(checks & " checks, " & failures & " failures")
        Return If(failures = 0, 0, 1)
    End Function
End Module
