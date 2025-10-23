# Path to your Rust executable (Release build)
$exePath = "C:\Users\AJ017541\Fill_missing\target\release\Benchmark.exe"

# Ensure the executable exists
if (-Not (Test-Path $exePath)) {
    Write-Host "Error: Executable not found at $exePath"
    exit 1
}

# Start the process and get process info
$proc = Start-Process -FilePath $exePath -PassThru

# Measure peak memory usage while the process runs
while (-not $proc.HasExited) {
    $proc.Refresh()
    $peakMemMB = [math]::Max($peakMemMB, $proc.WorkingSet64 / 1MB)
    Start-Sleep -Milliseconds 50
}

# Get execution time
$time = $proc.ExitTime - $proc.StartTime

Write-Host "================= Rust Profiling ================="
Write-Host "Execution Time      : $($time.TotalSeconds) seconds"
Write-Host "Peak Memory Usage   : $([math]::Round($peakMemMB, 2)) MB"
Write-Host "=================================================="
