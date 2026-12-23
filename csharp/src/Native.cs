using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.Viewfactor;

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativeDetail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public fixed byte Field[32];
    public fixed byte Reason[128];
}

internal static unsafe partial class Native
{
    internal const string Lib = "ricemath_viewfactor_capi";
    internal const string EnvVar = "RICEMATH_VIEWFACTOR_LIB";

    static Native()
    {
        NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, Resolve);
    }

    internal static string FileName =>
        OperatingSystem.IsWindows() ? Lib + ".dll" :
        OperatingSystem.IsMacOS() ? "lib" + Lib + ".dylib" :
        "lib" + Lib + ".so";

    internal static T* Ptr<T>(T* p, T* dummy)
        where T : unmanaged => p == null ? dummy : p;

    internal static double Check(int code, in NativeDetail detail, double result) =>
        code == 0 ? result : throw ViewFactorException.From(code, in detail);

    internal static float Check(int code, in NativeDetail detail, float result) =>
        code == 0 ? result : throw ViewFactorException.From(code, in detail);

    internal static void Need3<T>(ReadOnlySpan<T> p, string name)
    {
        if (p.Length != 3)
        {
            throw ViewFactorException.Invalid(name, "must have 3 items");
        }
    }

    [LibraryImport(Lib, EntryPoint = "rm_viewfactor_version")]
    internal static partial nint Version();

    private static nint Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Lib)
        {
            return 0;
        }

        string? file = Environment.GetEnvironmentVariable(EnvVar);
        if (!string.IsNullOrEmpty(file))
        {
            if (NativeLibrary.TryLoad(file, out nint handle))
            {
                return handle;
            }

            throw new DllNotFoundException(
                $"The environment variable {EnvVar} names the file '{file}', and it cannot be loaded. Set it to the full path of {FileName}.");
        }

        string rid = RuntimeInformation.RuntimeIdentifier;
        string basic = (OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux")
            + "-" + RuntimeInformation.ProcessArchitecture.ToString().ToLowerInvariant();
        string[] candidates =
        [
            Path.Combine(AppContext.BaseDirectory, "runtimes", rid, "native", FileName),
            Path.Combine(AppContext.BaseDirectory, "runtimes", basic, "native", FileName),
            Path.Combine(AppContext.BaseDirectory, FileName),
        ];
        foreach (string candidate in candidates)
        {
            if (File.Exists(candidate) && NativeLibrary.TryLoad(candidate, out nint packaged))
            {
                return packaged;
            }
        }

        if (NativeLibrary.TryLoad(Lib, assembly, path, out nint system) || NativeLibrary.TryLoad(FileName, assembly, path, out system))
        {
            return system;
        }

        throw new DllNotFoundException(
            $"The C library file {FileName} was not found. Set the environment variable {EnvVar} to its full path, or put {FileName} next to the program or in the system library path.");
    }
}
