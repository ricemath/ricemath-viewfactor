Imports System
Imports System.Collections.Generic
Imports System.Globalization
Imports System.IO
Imports System.Linq
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.Viewfactor

' Tests of the Visual Basic calls of the C# assembly. The exit code is not 0 when a check fails.
' One call of each form: numbers, Single, array, structure, measured number, rejected input.
Module Tests
    Private failures As Integer

    Function Main() As Integer
        Dim root As String = FindRoot()
        Run("replay", Sub() Replay(root))
        Run("uncertain", Sub() Uncertain(root))
        Run("errors", AddressOf Errors)
        Run("page", Sub() Page(root))
        Console.WriteLine(If(failures = 0, "vb tests: ok", "vb tests: " & failures.ToString(CultureInfo.InvariantCulture) & " failed"))
        Return If(failures = 0, 0, 1)
    End Function

    Private Sub Run(name As String, test As Action)
        Try
            test()
            Console.WriteLine(name & ": done")
        Catch e As Exception
            Fail(name & ": " & e.ToString())
        End Try
    End Sub

    Private Sub Fail(message As String)
        failures += 1
        Console.Error.WriteLine("FAIL " & message)
    End Sub

    Private Sub Check(condition As Boolean, message As String)
        If Not condition Then Fail(message)
    End Sub

    Private Function FindRoot() As String
        Dim dir As String = Directory.GetCurrentDirectory()
        While dir IsNot Nothing AndAlso Not File.Exists(Path.Combine(dir, "tests", "fixtures", "values.tsv"))
            dir = Path.GetDirectoryName(dir)
        End While
        If dir Is Nothing Then Throw New InvalidOperationException("run the tests inside the repository")
        Return dir
    End Function

    Private Function Num(s As String) As Double
        Select Case s.ToLowerInvariant()
            Case "inf", "+inf", "infinity"
                Return Double.PositiveInfinity
            Case "-inf", "-infinity"
                Return Double.NegativeInfinity
            Case "nan"
                Return Double.NaN
            Case Else
                Return Double.Parse(s, CultureInfo.InvariantCulture)
        End Select
    End Function

    Private Function Near(a As Double, b As Double) As Boolean
        Return Math.Abs(a - b) <= 1.0E-9 * Math.Abs(b) + 1.0E-14
    End Function

    ' The functions that the replay calls from Visual Basic, one for each form.
    Private ReadOnly Forms As String() = {"parallel_rectangles", "summation_remainder", "parallel_rectangles_offset"}

    Private Function Call64(fn As String, v As List(Of Double)) As Double
        Select Case fn
            Case "parallel_rectangles"
                Return ViewFactor.ParallelRectangles(v(0), v(1), v(2))
            Case "summation_remainder"
                Return ViewFactor.SummationRemainder(v.ToArray())
            Case Else
                Return ViewFactor.ParallelRectanglesOffset(New Rect(v(0), v(1), v(2), v(3)), New Rect(v(4), v(5), v(6), v(7)), v(8))
        End Select
    End Function

    Private Function Call32(fn As String, v As List(Of Double)) As Double
        Dim s As Single() = v.Select(Function(d) CSng(d)).ToArray()
        Select Case fn
            Case "parallel_rectangles"
                Return ViewFactor.ParallelRectangles(s(0), s(1), s(2))
            Case "summation_remainder"
                Return ViewFactor.SummationRemainder(s)
            Case Else
                Return ViewFactor.ParallelRectanglesOffset(New RectF32(s(0), s(1), s(2), s(3)), New RectF32(s(4), s(5), s(6), s(7)), s(8))
        End Select
    End Function

    Private Sub Replay(root As String)
        Dim rows As Integer = ReplayFile(Path.Combine(root, "tests", "fixtures", "values.tsv"), False)
        rows += ReplayFile(Path.Combine(root, "tests", "fixtures", "values_f32.tsv"), True)
        Check(rows > 20, "rows replayed: " & rows.ToString(CultureInfo.InvariantCulture))
        Console.WriteLine("replayed " & rows.ToString(CultureInfo.InvariantCulture) & " rows")
    End Sub

    Private Function ReplayFile(file As String, single As Boolean) As Integer
        Dim eps As Double = If(single, Math.Pow(2, -23), Math.Pow(2, -52))
        Dim header As List(Of String) = Nothing
        Dim rows As Integer = 0
        For Each line As String In File.ReadAllLines(file)
            If line.Length = 0 OrElse line(0) = "#"c Then Continue For
            Dim cells As String() = line.Split(ControlChars.Tab)
            If header Is Nothing Then
                header = New List(Of String)(cells)
                Continue For
            End If
            Dim fn As String = cells(header.IndexOf("function"))
            If Not Forms.Contains(fn) Then Continue For
            Dim v As New List(Of Double)
            For i As Integer = 1 To 9
                Dim cell As String = cells(header.IndexOf("a" & i.ToString(CultureInfo.InvariantCulture)))
                If cell <> "-" Then v.Add(Num(cell))
            Next
            rows += 1
            Dim where As String = Path.GetFileName(file) & " " & fn
            Dim y As Double = Double.NaN
            Dim thrown As ViewFactorException = Nothing
            Try
                y = If(single, Call32(fn, v), Call64(fn, v))
            Catch e As ViewFactorException
                thrown = e
            End Try
            Dim errText As String = cells(header.IndexOf("error"))
            If errText <> "-" Then
                Dim good As Boolean = thrown IsNot Nothing
                If good AndAlso errText = "NoValue" Then
                    good = thrown.Kind = ErrorKind.NoValue
                ElseIf good AndAlso errText.StartsWith("InvalidInput:", StringComparison.Ordinal) Then
                    good = thrown.Kind = ErrorKind.InvalidInput AndAlso thrown.Field = errText.Substring("InvalidInput:".Length)
                End If
                Check(good, where & ": expected " & errText)
                Continue For
            End If
            Check(thrown Is Nothing, where & ": unexpected exception")
            If thrown IsNot Nothing Then Continue For
            Dim o As Double = Num(cells(header.IndexOf("o")))
            Dim bound As Double = Num(cells(header.IndexOf("k"))) * eps * Num(cells(header.IndexOf("scale")))
            Check(Math.Abs(y - o) <= bound AndAlso Not Double.IsNaN(y), where & ": got " & y.ToString("R", CultureInfo.InvariantCulture))
        Next
        Return rows
    End Function

    ' Measured numbers: the value, the standard deviation and the gradient of tests/data/uncertain_reference.tsv.
    Private Sub Uncertain(root As String)
        Dim rows As Integer = 0
        For Each line As String In File.ReadAllLines(Path.Combine(root, "tests", "data", "uncertain_reference.tsv"))
            If line.Length = 0 OrElse line(0) = "#"c Then Continue For
            Dim cells As String() = line.Split(ControlChars.Tab)
            If cells(0) <> "parallel_rectangles" Then Continue For
            Dim x As Double() = cells(1).Split(","c).Select(Function(t) Num(t)).ToArray()
            Dim u As Double() = cells(2).Split(","c).Select(Function(t) Num(t)).ToArray()
            Dim g As Double() = cells(3).Split(","c).Select(Function(t) Num(t)).ToArray()
            Dim r As MeasuredResult = ViewFactor.ParallelRectangles(New Measured(x(0), u(0)), New Measured(x(1), u(1)), New Measured(x(2), u(2)))
            Check(r.Value = ViewFactor.ParallelRectangles(x(0), x(1), x(2)), "value differs from the plain call")
            Check(Near(r.StdDev, Num(cells(4))), "std_dev " & r.StdDev.ToString("R", CultureInfo.InvariantCulture))
            Check(r.Gradient.Length = g.Length AndAlso r.Gradient.Zip(g, Function(p, q) Near(p, q)).All(Function(b) b), "gradient")
            rows += 1
        Next
        Check(rows > 0, "no uncertain row was replayed")
        Dim bad As ViewFactorException = Nothing
        Try
            Dim m As New Measured(1.0, -1.0)
            Check(False, "a negative standard deviation was accepted: " & m.ToString())
        Catch e As ViewFactorException
            bad = e
        End Try
        Check(bad IsNot Nothing AndAlso bad.Field = "std_dev", "the error of a negative standard deviation names std_dev")
    End Sub

    ' A rejected input throws an exception that has the kind and the field.
    Private Sub Errors()
        Dim caught As ViewFactorException = Nothing
        Try
            ViewFactor.ParallelRectangles(-1.0, 1.0, 1.0)
        Catch e As ViewFactorException
            caught = e
        End Try
        Check(caught IsNot Nothing, "no exception for a side of -1")
        If caught IsNot Nothing Then
            Check(caught.Kind = ErrorKind.InvalidInput, "kind: " & caught.Kind.ToString())
            Check(caught.Field = "a", "field: " & caught.Field)
        End If
    End Sub

    Private Function Pascal(snake As String) As String
        Return String.Concat(snake.Split("_"c).Select(Function(p) Char.ToUpperInvariant(p(0)) & p.Substring(1)))
    End Function

    ' Each function name on the page (a ### header) is a method of the assembly.
    Private Sub Page(root As String)
        Dim text As String = File.ReadAllText(Path.Combine(root, "vb", "README.md"))
        Dim names As New HashSet(Of String)(GetType(ViewFactor).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name))
        Dim count As Integer = 0
        For Each m As Match In Regex.Matches(text, "^### +`?([A-Za-z0-9]+)`?\s*$", RegexOptions.Multiline)
            count += 1
            Check(names.Contains(m.Groups(1).Value), "the page names " & m.Groups(1).Value & ", which the assembly does not have")
        Next
        Check(count > 50, "functions on the page: " & count.ToString(CultureInfo.InvariantCulture))
    End Sub
End Module
