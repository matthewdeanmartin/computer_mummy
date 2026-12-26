# Only manual hardware probes run PowerShell. A missing counter must never
# be interpreted as zero errors or zero wear.
[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false)
$result = @{ wear = @(); memory_modules = @(); whea = $null }
try {
    $result.wear = @(Get-CimInstance -Namespace root/Microsoft/Windows/Storage -ClassName MSFT_StorageReliabilityCounter -OperationTimeoutSec 5 -ErrorAction Stop |
        Where-Object { $null -ne $_.Wear } |
        ForEach-Object { @{device_id=[string]$_.DeviceId; percent=$_.Wear} })
} catch { }
try {
    $result.memory_modules = @(Get-CimInstance Win32_PhysicalMemory -OperationTimeoutSec 5 -ErrorAction Stop |
        ForEach-Object { @{
            manufacturer = ([string]$_.Manufacturer).Trim()
            part_number = ([string]$_.PartNumber).Trim()
            capacity_bytes = $_.Capacity
        } })
} catch { }
try {
    $oldest = Get-WinEvent -LogName System -Oldest -MaxEvents 1 -ErrorAction Stop
    $since = (Get-Date).AddDays(-30)
    if ($oldest.TimeCreated -gt $since) { $since = $oldest.TimeCreated }
    $filter = @{ LogName='System'; ProviderName='Microsoft-Windows-WHEA-Logger'; StartTime=$since }
    try {
        $count = (Get-WinEvent -FilterHashtable $filter -ErrorAction Stop | Measure-Object).Count
    } catch {
        if ($_.FullyQualifiedErrorId -notlike 'NoMatchingEventsFound,*') { throw }
        $count = 0
    }
    $result.whea = @{ since = ([DateTimeOffset]$since).ToUnixTimeSeconds(); events = $count }
} catch { }
ConvertTo-Json -InputObject $result -Depth 4 -Compress
