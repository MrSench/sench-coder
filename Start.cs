using System;
using System.Diagnostics;
using System.IO;
using System.IO.Compression;
using System.Text.RegularExpressions;

class Start
{
    static string Root = AppDomain.CurrentDomain.BaseDirectory.TrimEnd(Path.DirectorySeparatorChar, Path.AltDirectorySeparatorChar);
    static string CargoToml = Path.Combine(AppDomain.CurrentDomain.BaseDirectory.TrimEnd(Path.DirectorySeparatorChar, Path.AltDirectorySeparatorChar), "Cargo.toml");

    static void Main()
    {
        Console.Title = "Sench Coder - Build & Package";
        Console.WriteLine("=== Sench Coder: сборка и упаковка ===");
        Console.WriteLine("Корень: " + Root);
        Console.WriteLine();

        if (!File.Exists(CargoToml))
        {
            Console.WriteLine("ОШИБКА: Cargo.toml не найден.");
            Pause();
            return;
        }

        string current = ReadVersion();
        Console.WriteLine("Текущая версия: " + current);
        Console.Write("Повысить версию? (y/N): ");
        string ans = (Console.ReadLine() ?? "").Trim().ToLowerInvariant();
        if (ans == "y" || ans == "yes" || ans == "д" || ans == "да")
        {
            Console.Write("Новая версия (Enter = " + BumpPatch(current) + "): ");
            string nv = (Console.ReadLine() ?? "").Trim();
            if (nv == "") nv = BumpPatch(current);
            if (!Regex.IsMatch(nv, @"^\d+\.\d+\.\d+$"))
            {
                Console.WriteLine("Неверный формат версии (ожидается X.Y.Z).");
                Pause();
                return;
            }
            WriteVersion(nv);
            Console.WriteLine(current + " -> " + nv);
        }
        else
        {
            Console.WriteLine("Версия не изменена.");
        }
        Console.WriteLine();

        Console.WriteLine("=== cargo build --release ===");
        if (Run("cargo", "build --release", Root) != 0)
        {
            Console.WriteLine("ОШИБКА сборки.");
            Pause();
            return;
        }
        Console.WriteLine("Сборка OK.");
        Console.WriteLine();

        string binPath = FindBinary();
        if (binPath == null)
        {
            Console.WriteLine("ОШИБКА: бинарник не найден в target/release.");
            Pause();
            return;
        }
        string binName = Path.GetFileName(binPath);

        string launchFile = Path.Combine(Root, "SenchCoder-Launch.cmd");
        File.WriteAllText(launchFile,
            "@echo off\r\n" +
            "setlocal\r\n" +
            "cd /d \"%~dp0\"\r\n" +
            "\"target\\release\\" + binName + "\" %*\r\n");
        Console.WriteLine("Launch: " + Path.GetFileName(launchFile));

        string installerFile = Path.Combine(Root, "SenchCoder-Installer.zip");
        if (File.Exists(installerFile)) File.Delete(installerFile);
        using (var zip = ZipFile.Open(installerFile, ZipArchiveMode.Create))
        {
            zip.CreateEntryFromFile(binPath, binName);
            zip.CreateEntryFromFile(launchFile, Path.GetFileName(launchFile));
        }
        Console.WriteLine("Installer: " + Path.GetFileName(installerFile));

        Console.WriteLine();
        Console.WriteLine("Готово.");
        Pause();
    }

    static string FindBinary()
    {
        string dir = Path.Combine(Root, "target", "release");
        foreach (string name in new[] { "sench-coder.exe", "jcode.exe" })
        {
            string p = Path.Combine(dir, name);
            if (File.Exists(p)) return p;
        }
        if (Directory.Exists(dir))
        {
            foreach (string p in Directory.GetFiles(dir, "*.exe"))
            {
                if (Path.GetFileName(p).Equals("build-script-build.exe", StringComparison.OrdinalIgnoreCase)) continue;
                return p;
            }
        }
        return null;
    }

    static string ReadVersion()
    {
        foreach (string line in File.ReadAllLines(CargoToml))
        {
            Match m = Regex.Match(line, @"^version\s*=\s*""([^""]+)""");
            if (m.Success) return m.Groups[1].Value;
        }
        return "0.0.0";
    }

    static void WriteVersion(string v)
    {
        string[] lines = File.ReadAllLines(CargoToml);
        for (int i = 0; i < lines.Length; i++)
            if (Regex.IsMatch(lines[i], @"^version\s*="))
            { lines[i] = "version = \"" + v + "\""; break; }
        File.WriteAllLines(CargoToml, lines);
    }

    static string BumpPatch(string v)
    {
        string[] parts = v.Split('.');
        int p;
        if (parts.Length == 3 && int.TryParse(parts[2], out p))
            return parts[0] + "." + parts[1] + "." + (p + 1);
        return v + ".1";
    }

    static int Run(string exe, string args, string cwd)
    {
        var psi = new ProcessStartInfo(exe, args) { WorkingDirectory = cwd, UseShellExecute = false, RedirectStandardOutput = true, RedirectStandardError = true };
        psi.EnvironmentVariables["CARGO_BUILD_RUSTC_WRAPPER"] = "";
        psi.EnvironmentVariables["RUSTC_WRAPPER"] = "";
        using (var p = Process.Start(psi))
        {
            if (p == null) return -1;
            p.OutputDataReceived += (s, e) => { if (e.Data != null) Console.WriteLine(e.Data); };
            p.ErrorDataReceived += (s, e) => { if (e.Data != null) Console.WriteLine(e.Data); };
            p.BeginOutputReadLine();
            p.BeginErrorReadLine();
            p.WaitForExit();
            return p.ExitCode;
        }
    }

    static void Pause()
    {
        Console.WriteLine();
        Console.Write("Нажмите Enter для выхода...");
        Console.ReadLine();
    }
}
