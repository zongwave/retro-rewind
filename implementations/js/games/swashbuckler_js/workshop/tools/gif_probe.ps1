Add-Type -AssemblyName System.Drawing
$gif = [System.Drawing.Image]::FromFile('C:\Zong\Code\retro-rewind\implementations\js\games\swashbuckler_js\workshop\_unzip_en\swashbuckler_1.gif')
$bmp = New-Object System.Drawing.Bitmap $gif
Write-Output ("size " + $bmp.Width + "x" + $bmp.Height)
$palette = @(
  @{n='K'; c=@(4,2,4)},      # black
  @{n='W'; c=@(252,254,252)},# white
  @{n='B'; c=@(4,2,252)},    # blue
  @{n='O'; c=@(252,130,4)},  # orange
  @{n='G'; c=@(4,254,4)},    # green
  @{n='M'; c=@(252,2,252)}   # magenta
)
function Classify($px) {
  $best='?'; $bd=1e9
  foreach ($p in $palette) {
    $d = ($px.R - $p.c[0])*($px.R - $p.c[0]) + ($px.G - $p.c[1])*($px.G - $p.c[1]) + ($px.B - $p.c[2])*($px.B - $p.c[2])
    if ($d -lt $bd) { $bd=$d; $best=$p.n }
  }
  if ($bd -gt 9000) { return '?' }
  return $best
}
foreach ($off in @(@(0,0),@(1,1))) {
  $bx=$off[0]; $by=$off[1]
  # print first 24 rows (every row), sampling pairs, every other pixel-x for width
  $lines = @()
  for ($y=0; $y -lt 8; $y++) {
    $sb = ''
    for ($x=0; $x -lt 140; $x++) {
      $c1 = $bmp.GetPixel($bx+2*$x, $by+$y)
      $c2 = $bmp.GetPixel($bx+2*$x+1, $by+$y)
      $a = Classify $c1; $b = Classify $c2
      if ($a -eq $b) { $sb += $a } else { $sb += [string]$a + [string]$b }
    }
    $lines += ("y" + $y + " " + $sb)
  }
  Write-Output ("=== offset " + $bx + "," + $by + " (chars=pixels 0..279 compressed) ===")
  $lines | ForEach-Object { Write-Output $_ }
}
$bmp.Dispose(); $gif.Dispose()
