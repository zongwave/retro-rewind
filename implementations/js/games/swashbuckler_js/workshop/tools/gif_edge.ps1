Add-Type -AssemblyName System.Drawing
$gif = [System.Drawing.Image]::FromFile('C:\Zong\Code\retro-rewind\implementations\js\games\swashbuckler_js\workshop\_unzip_en\swashbuckler_1.gif')
$bmp = New-Object System.Drawing.Bitmap $gif
# raw dots: dump first 60 dot-cols of dot-rows 0..12, and last 40 dot cols of a middle row
for ($r=0; $r -lt 14; $r++) {
  $s=''
  for ($c=0; $c -lt 30; $c++) { $p=$bmp.GetPixel($c,$r); $s += ('{0:X2}{1:X2}{2:X2} ' -f $p.R,$p.G,$p.B) }
  Write-Output ("row" + $r + " L: " + $s)
}
for ($r=0; $r -lt 6; $r++) {
  $s=''
  for ($c=522; $c -lt 562; $c++) { $p=$bmp.GetPixel($c,$r+2); $s += ('{0:X2} ' -f $p.R) }
  Write-Output ("row" + ($r+2) + " R: " + $s)
}
# bottom rows
for ($r=376; $r -lt 386; $r++) {
  $p=$bmp.GetPixel(280,$r); Write-Output ("col280 row" + $r + " " + ('{0:X2}{1:X2}{2:X2}' -f $p.R,$p.G,$p.B))
}
$bmp.Dispose(); $gif.Dispose()
