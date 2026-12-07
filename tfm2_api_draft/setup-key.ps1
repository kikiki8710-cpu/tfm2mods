$ErrorActionPreference = 'Stop'
$directory = Join-Path $env:LOCALAPPDATA 'TFM2ApiDraft'
$secret = Read-Host 'OpenAI API key' -AsSecureString
$secretPointer = [Runtime.InteropServices.Marshal]::SecureStringToBSTR($secret)
try {
    $apiKey = [Runtime.InteropServices.Marshal]::PtrToStringBSTR($secretPointer).Trim()
    if ($apiKey -notmatch '^[!-~]{1,4096}$') { throw 'Enter a single API key.' }
    [IO.Directory]::CreateDirectory($directory) | Out-Null
    [IO.File]::WriteAllText((Join-Path $directory 'openai-key.txt'), $apiKey, [Text.UTF8Encoding]::new($false))
    Write-Host 'TFM2 API Draft key saved for this Windows account.'
} finally {
    [Runtime.InteropServices.Marshal]::ZeroFreeBSTR($secretPointer)
    $secret.Dispose()
    $apiKey = $null
}
