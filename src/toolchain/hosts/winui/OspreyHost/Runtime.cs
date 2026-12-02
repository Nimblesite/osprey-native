using System.Globalization;
using System.Runtime.InteropServices;

namespace Osprey.Host.WinUI;

/// <summary>
/// Loads the Windows App SDK runtime the self-contained host ships beside itself, before any WinRT
/// type is activated ([WINUI-HOST-DEPLOY]). It stands in for the SDK's own auto-initializer, whose
/// import searches every DLL folder: this one looks only in the safe default folders (the host's own and System32), so no other folder can
/// plant the runtime.
/// </summary>
static partial class Runtime
{
    /// <summary>Points the runtime at this process's folder and loads it, or says why it did not load.</summary>
    public static string? Load()
    {
        Environment.SetEnvironmentVariable("MICROSOFT_WINDOWSAPPRUNTIME_BASE_DIRECTORY", AppContext.BaseDirectory);
        // The stamp keeps a child process from reusing this folder's resources ([WINUI-HOST-SANDBOX]).
        Environment.SetEnvironmentVariable(
            "MICROSOFT_WINDOWSAPPRUNTIME_BASE_DIRECTORY_PID",
            Environment.ProcessId.ToString(CultureInfo.InvariantCulture));
        var status = EnsureIsLoaded();
        return status < 0 ? $"the Windows App SDK runtime did not load (HRESULT 0x{status:X8})" : null;
    }

    [DefaultDllImportSearchPaths(DllImportSearchPath.SafeDirectories)]
    [LibraryImport("Microsoft.WindowsAppRuntime.dll", EntryPoint = "WindowsAppRuntime_EnsureIsLoaded")]
    private static partial int EnsureIsLoaded();
}
