function go {
    param(
        [Parameter(Position = 0)]
        [string]$Arg1,

        [Parameter(Position = 1, ValueFromRemainingArguments = $true)]
        [string[]]$Rest
    )

    # 1. Forward management commands directly to go-core.exe
    if ($Arg1 -in @("list", "add", "remove") -or -not $Arg1) {
        & go-core.exe $Arg1 @Rest
        return
    }

    # 2. Check for action flags: `go code <key>` or `go open <key>`
    $action = "cd"
    $keyword = $Arg1
    if ($Arg1 -in @("code", "open") -and $Rest.Count -gt 0) {
        $action = $Arg1
        $keyword = $Rest[0]
    }

    # 3. Resolve target via go-core.exe
    $target = & go-core.exe $keyword
    if ($LASTEXITCODE -ne 0) { return }

    # 4. Execute the action
    if ($target -match "^https?://") {
        Start-Process $target
    }
    elseif ($action -eq "code") {
        code $target
    }
    elseif ($action -eq "open") {
        explorer.exe $target
    }
    else {
        Set-Location $target
    }
}
