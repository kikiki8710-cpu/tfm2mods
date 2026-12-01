using System;
using System.Diagnostics;
using System.Drawing;
using System.IO;
using System.Runtime.InteropServices;
using System.Threading.Tasks;
using System.Windows.Forms;
using Microsoft.Web.WebView2.Core;
using Microsoft.Web.WebView2.WinForms;

internal sealed class Workbench : Form
{
    private const int OpenFeature = 0x8039;
    private const int WM_DPICHANGED = 0x02E0;
    private static readonly string[] Features = { "", "replay", "custom", "rules", "mods", "skill" };
    private readonly IntPtr game;
    private readonly int gamePid;
    private readonly string root;
    private readonly string readyFile;
    private readonly string transferFile;
    private readonly WebView2 view = new WebView2();
    private readonly Label status = new Label();
    private readonly Timer timer = new Timer { Interval = 180 };
    private Process server;
    private Job job;
    private CoreWebView2 page;
    private Uri origin;
    private int feature;
    private bool quitting;
    private bool requested = true;
    private bool initialized;
    private bool pendingFeature = true;

    [STAThread]
    private static void Main(string[] args)
    {
        int pid, feature;
        long window;
        if (args.Length != 3 || !int.TryParse(args[0], out pid) ||
            !long.TryParse(args[1], out window) || !int.TryParse(args[2], out feature) ||
            feature < 1 || feature >= Features.Length)
            return;

        SetProcessDpiAwarenessContext(new IntPtr(-4));
        Application.EnableVisualStyles();
        using (var host = new Workbench(pid, new IntPtr(window), feature))
            if (host.GameIsAlive()) Application.Run(host);
    }

    private Workbench(int pid, IntPtr window, int initialFeature)
    {
        game = window;
        gamePid = pid;
        feature = initialFeature;
        root = AppDomain.CurrentDomain.BaseDirectory;
        readyFile = Path.Combine(root, "port-" + gamePid + ".txt");
        transferFile = Path.Combine(root, "skill-" + gamePid + ".json");
        Text = "TFM2 Battle Lab " + gamePid;
        FormBorderStyle = FormBorderStyle.None;
        ShowInTaskbar = false;
        StartPosition = FormStartPosition.Manual;
        BackColor = Color.FromArgb(20, 22, 30);
        status.Dock = DockStyle.Fill;
        status.TextAlign = ContentAlignment.MiddleCenter;
        status.ForeColor = Color.FromArgb(218, 240, 235);
        status.Font = new Font("Malgun Gothic", 11.5f);
        status.Text = "전투 실험실을 여는 중입니다…";
        status.Click += (sender, e) => { if (!initialized) ReturnToGame(); };
        view.Dock = DockStyle.Fill;
        view.Visible = false;
        Controls.Add(view);
        Controls.Add(status);
        timer.Tick += (sender, e) => UpdateOwner();
        Shown += async (sender, e) => await StartAsync();
    }

    protected override void OnHandleCreated(EventArgs e)
    {
        base.OnHandleCreated(e);
        SetWindowLongPtr(Handle, -8, game);
        FitOwner();
    }

    protected override void WndProc(ref Message message)
    {
        if (message.Msg == OpenFeature)
        {
            int next = message.WParam.ToInt32();
            if (next > 0 && next < Features.Length)
            {
                feature = next;
                requested = true;
                FitOwner();
                Show();
                Activate();
                if (initialized) _ = OpenFeatureAsync();
                else pendingFeature = true;
            }
            return;
        }
        base.WndProc(ref message);
        if (message.Msg == WM_DPICHANGED) FitOwner();
    }

    protected override void OnFormClosing(FormClosingEventArgs e)
    {
        if (!quitting && e.CloseReason == CloseReason.UserClosing)
        {
            e.Cancel = true;
            ReturnToGame();
            return;
        }
        base.OnFormClosing(e);
    }

    private async Task StartAsync()
    {
        timer.Start();
        try
        {
            var gameExe = Path.Combine(Path.GetFullPath(Path.Combine(root, "..")), "TeamfightManager2.exe");
            if (!File.Exists(gameExe)) throw new IOException("게임 파일을 찾을 수 없습니다.");
            File.Delete(readyFile);
            var start = new ProcessStartInfo(Path.Combine(root, "battle_lab.exe"))
            {
                WorkingDirectory = root, UseShellExecute = false, CreateNoWindow = true
            };
            start.EnvironmentVariables["BL_ROOT"] = root;
            start.EnvironmentVariables["BL_GAME"] = Path.GetDirectoryName(gameExe);
            start.EnvironmentVariables["BL_PORT"] = "0";
            start.EnvironmentVariables["BL_NO_BROWSER"] = "1";
            start.EnvironmentVariables["BL_EMBEDDED"] = "1";
            start.EnvironmentVariables["BL_READY"] = readyFile;
            job = new Job();
            server = Process.Start(start);
            job.Attach(server);

            int port = 0;
            for (int i = 0; i < 400 && !quitting; i++)
            {
                if (server.HasExited) throw new IOException("계산 서버가 시작 중 종료됐습니다.");
                if (File.Exists(readyFile) && int.TryParse(File.ReadAllText(readyFile), out port) &&
                    port > 0 && port <= 65535) break;
                await Task.Delay(150);
            }
            if (quitting) return;
            if (port <= 0 || port > 65535) throw new IOException("계산 서버의 응답 시간이 초과됐습니다.");
            origin = new Uri("http://127.0.0.1:" + port + "/");
            var env = await CoreWebView2Environment.CreateAsync(null, Path.Combine(root, "webview-profile"));
            if (quitting) return;
            await view.EnsureCoreWebView2Async(env);
            if (quitting) return;
            page = view.CoreWebView2;
            page.Settings.AreDefaultContextMenusEnabled = false;
            page.Settings.AreDevToolsEnabled = false;
            page.Settings.IsStatusBarEnabled = false;
            page.NavigationStarting += (sender, e) =>
            {
                Uri uri;
                e.Cancel = !Uri.TryCreate(e.Uri, UriKind.Absolute, out uri) || uri.GetLeftPart(UriPartial.Authority) != origin.GetLeftPart(UriPartial.Authority);
            };
            page.NewWindowRequested += (sender, e) => { e.Handled = true; };
            page.WebMessageReceived += (sender, e) =>
            {
                if (e.Source.StartsWith(origin.AbsoluteUri, StringComparison.Ordinal) && e.TryGetWebMessageAsString() == "return")
                    ReturnToGame();
            };
            page.NavigationCompleted += async (sender, e) =>
            {
                if (quitting) return;
                if (!e.IsSuccess) { ShowError("실험실 화면을 불러올 수 없습니다."); return; }
                initialized = true;
                status.Visible = false;
                view.Visible = true;
                if (!requested) Hide();
                if (pendingFeature)
                {
                    pendingFeature = false;
                    await OpenFeatureAsync();
                }
            };
            string langPath = Path.Combine(root, "presets", "_language.json");
            string language = File.Exists(langPath) ? File.ReadAllText(langPath).Trim() : "ko";
            if (language != "en") language = "ko";
            view.Source = new Uri(origin, "?window=game&tab=" + Features[feature] + "&lang=" + language);
        }
        catch (Exception e)
        {
            if (!quitting) ShowError(e.Message);
        }
    }

    private async Task OpenFeatureAsync()
    {
        if (page == null || quitting) return;
        try
        {
            string snapshot = File.Exists(transferFile) ? File.ReadAllText(transferFile) : "null";
            if (snapshot.Length > 64000) snapshot = "null";
            File.Delete(transferFile);
            await page.ExecuteScriptAsync("window.openGameLabTab?.(" + Quote(Features[feature]) + "," + Quote(snapshot) + ")");
        }
        catch (Exception e)
        {
            if (!quitting) ShowError(e.Message);
        }
    }

    private static string Quote(string value)
    {
        return "\"" + value.Replace("\\", "\\\\").Replace("\"", "\\\"").Replace("\r", "\\r")
            .Replace("\n", "\\n").Replace("\u2028", "\\u2028").Replace("\u2029", "\\u2029") + "\"";
    }

    private void ShowError(string message)
    {
        initialized = false;
        view.Visible = false;
        status.Visible = true;
        status.Text = "전투 실험실을 열 수 없습니다.\n" + message + "\n\n화면을 눌러 스킬 실험실로 돌아가기";
        try { File.AppendAllText(Path.Combine(root, "workbench.log"), DateTime.Now + " " + message + Environment.NewLine); }
        catch (IOException) { }
    }

    private void ReturnToGame()
    {
        requested = false;
        if (initialized) _ = page.ExecuteScriptAsync("window.pauseGameLab?.()");
        Hide();
        if (GameIsAlive()) SetForegroundWindow(game);
        if (!initialized) Quit();
    }

    private bool GameIsAlive()
    {
        int pid;
        return GetWindowThreadProcessId(game, out pid) != 0 && pid == gamePid;
    }

    private void UpdateOwner()
    {
        if (!GameIsAlive()) { Quit(); return; }
        if (server != null && server.HasExited && initialized)
            ShowError("계산 서버가 종료됐습니다. 돌아간 뒤 다시 열 수 있습니다.");
        if (!requested) return;
        if (IsIconic(game)) { if (Visible) Hide(); return; }
        FitOwner();
        if (!Visible) Show();
    }

    private void FitOwner()
    {
        Rect rect;
        var corner = new Point();
        if (!GetClientRect(game, out rect) || !ClientToScreen(game, ref corner) || rect.Right < 50 || rect.Bottom < 50)
            return;
        var bounds = new Rectangle(corner.X, corner.Y, rect.Right, rect.Bottom);
        if (Bounds != bounds) Bounds = bounds;
    }

    private void Quit()
    {
        quitting = true;
        timer.Stop();
        if (job != null) job.Dispose();
        if (server != null)
        {
            try { if (!server.HasExited) server.Kill(); }
            catch (InvalidOperationException) { }
            server.Dispose();
        }
        try { File.Delete(readyFile); File.Delete(transferFile); }
        catch (IOException) { }
        Close();
    }

    private sealed class Job : IDisposable
    {
        private IntPtr handle = CreateJobObject(IntPtr.Zero, null);

        public void Attach(Process process)
        {
            if (handle == IntPtr.Zero) return;
            var limits = new ExtendedLimit();
            limits.Basic.Flags = 0x2000;
            if (SetInformationJobObject(handle, 9, ref limits, Marshal.SizeOf(typeof(ExtendedLimit))))
                AssignProcessToJobObject(handle, process.Handle);
        }

        public void Dispose()
        {
            if (handle == IntPtr.Zero) return;
            CloseHandle(handle);
            handle = IntPtr.Zero;
        }
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct Rect { public int Left, Top, Right, Bottom; }
    [StructLayout(LayoutKind.Sequential)]
    private struct BasicLimit
    {
        public long ProcessTime, JobTime;
        public uint Flags;
        public UIntPtr WorkMin, WorkMax;
        public uint ProcessLimit;
        public UIntPtr Affinity;
        public uint Priority, Scheduling;
    }
    [StructLayout(LayoutKind.Sequential)]
    private struct ExtendedLimit
    {
        public BasicLimit Basic;
        public ulong ReadOps, WriteOps, OtherOps, ReadBytes, WriteBytes, OtherBytes;
        public UIntPtr ProcessMemory, JobMemory, PeakProcess, PeakJob;
    }

    [DllImport("user32.dll")] private static extern bool SetProcessDpiAwarenessContext(IntPtr context);
    [DllImport("user32.dll", EntryPoint = "SetWindowLongPtrW")] private static extern IntPtr SetWindowLongPtr(IntPtr hwnd, int index, IntPtr value);
    [DllImport("user32.dll")] private static extern bool GetClientRect(IntPtr hwnd, out Rect rect);
    [DllImport("user32.dll")] private static extern bool ClientToScreen(IntPtr hwnd, ref Point point);
    [DllImport("user32.dll")] private static extern uint GetWindowThreadProcessId(IntPtr hwnd, out int pid);
    [DllImport("user32.dll")] private static extern bool SetForegroundWindow(IntPtr hwnd);
    [DllImport("user32.dll")] private static extern bool IsIconic(IntPtr hwnd);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode)] private static extern IntPtr CreateJobObject(IntPtr attributes, string name);
    [DllImport("kernel32.dll")] private static extern bool SetInformationJobObject(IntPtr job, int type, ref ExtendedLimit info, int length);
    [DllImport("kernel32.dll")] private static extern bool AssignProcessToJobObject(IntPtr job, IntPtr process);
    [DllImport("kernel32.dll")] private static extern bool CloseHandle(IntPtr handle);
}
