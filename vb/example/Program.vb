Imports System
Imports RiceMath.Viewfactor

Module Example
    Sub Main()
        Dim f As Double = ViewFactor.ParallelRectangles(1.0, 1.0, 1.0)
        Console.WriteLine("parallel rectangles: " & f.ToString("F6", Globalization.CultureInfo.InvariantCulture))
        Try
            ViewFactor.ParallelRectangles(-1.0, 1.0, 1.0)
        Catch e As ViewFactorException
            Console.WriteLine("kind: " & e.Kind.ToString())
            Console.WriteLine("field: " & e.Field)
            Console.WriteLine("reason: " & e.Reason)
        End Try
    End Sub
End Module
