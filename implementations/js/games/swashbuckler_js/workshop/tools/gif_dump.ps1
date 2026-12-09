Add-Type -AssemblyName System.Drawing
$gif = [System.Drawing.Image]::FromFile('C:\Zong\Code\retro-rewind\implementations\js\games\swashbuckler_js\workshop\_unzip_en\swashbuckler_1.gif')
$bmp = New-Object System.Drawing.Bitmap $gif
$W=$bmp.Width; $H=$bmp.Height
$cls = New-Object char[] ($W*$H)
$rect = New-Object System.Drawing.Rectangle 0,0,$W,$H
$data = $bmp.LockBits($rect, [System.Drawing.Imaging.ImageLockMode]::ReadOnly, [System.Drawing.Imaging.PixelFormat]::Format24bppRgb)
$bytes = New-Object byte[] ($data.Stride*$H)
[System.Runtime.InteropServices.Marshal]::Copy($data.Scan0, $bytes, 0, $bytes.Length)
$bmp.UnlockBits($data)
for ($y=0; $y -lt $H; $y++) {
  $rowOff = $y*$data.Stride
  for ($x=0; $x -lt $W; $x++) {
    $i=$rowOff+3*$x; $B=$bytes[$i]; $G=$bytes[$i+1]; $R=$bytes[$i+2]
    $c='?'
    if ($R -lt 40 -and $G -lt 40 -and $B -lt 40) { $c='K' }
    elseif ($R -gt 200 -and $G -gt 200 -and $B -gt 200) { $c='W' }
    elseif ($R -lt 60 -and $G -lt 60 -and $B -gt 180) { $c='B' }
    elseif ($R -gt 180 -and $G -lt 200 -and $B -lt 60) { $c='O' }
    elseif ($R -lt 60 -and $G -gt 180 -and $B -lt 60) { $c='G' }
    elseif ($R -gt 180 -and $G -lt 60 -and $B -gt 180) { $c='M' }
    elseif ($R -gt 180 -and $G -gt 150 -and $B -lt 200 -and $B -gt 120) { $c='w' }  # gray
    $cls[$y*$W+$x]=$c
  }
}
$sb = New-Object System.Text.StringBuilder
for ($y=0; $y -lt $H; $y++) {
  for ($x=0; $x -lt $W; $x++) { [void]$sb.Append($cls[$y*$W+$x]) }
  [void]$sb.Append("`n")
}
[IO.File]::WriteAllText('C:\Zong\Code\retro-rewind\implementations\js\games\swashbuckler_js\workshop\tools\dots1.txt', $sb.ToString())
Write-Output 'dumped'
$bmp.Dispose(); $gif.Dispose()
