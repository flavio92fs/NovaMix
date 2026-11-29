# Regenerate checked-in Windows icons. No external packages or fonts required.
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Drawing
$frames=@()
foreach($size in @(16,20,24,32,40,48,64,128,256)) {
    $bitmap=New-Object Drawing.Bitmap($size,$size,[Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $graphics=[Drawing.Graphics]::FromImage($bitmap)
    try {
        $graphics.Clear([Drawing.Color]::Transparent)
        $graphics.SmoothingMode=[Drawing.Drawing2D.SmoothingMode]::AntiAlias
        $path=New-Object Drawing.Drawing2D.GraphicsPath
        $margin=[Math]::Max(1,$size/32.0);$diameter=$size/2.0
        $right=$size-$margin-$diameter
        $path.AddArc([single]$margin,[single]$margin,[single]$diameter,[single]$diameter,180,90)
        $path.AddArc([single]$right,[single]$margin,[single]$diameter,[single]$diameter,270,90)
        $path.AddArc([single]$right,[single]$right,[single]$diameter,[single]$diameter,0,90)
        $path.AddArc([single]$margin,[single]$right,[single]$diameter,[single]$diameter,90,90)
        $path.CloseFigure()
        $background=New-Object Drawing.SolidBrush([Drawing.Color]::FromArgb(255,25,40,37))
        $foreground=New-Object Drawing.SolidBrush([Drawing.Color]::FromArgb(255,145,229,196))
        $graphics.FillPath($background,$path)
        # Symmetric bounds and even pixel widths keep all bars centred on every frame.
        $graphics.SmoothingMode=[Drawing.Drawing2D.SmoothingMode]::None
        $width=[Math]::Max(2,2*[Math]::Round($size/32.0))
        $knob=[Math]::Max(4,2*[Math]::Round(3*$size/32.0))
        $top=[Math]::Round($size*.25);$bottom=$size-$top
        for($bar=0;$bar -lt 3;$bar++) {
            $center=[Math]::Round($size*(.25+$bar*.25))
            $inset=if($bar -eq 1){0}else{[Math]::Round($size/16.0)}
            $graphics.FillRectangle($foreground,[single]($center-$width/2),[single]($top+$inset),[single]$width,[single]($bottom-$top-2*$inset))
            $knobCenter=[Math]::Round($size*(@(.4375,.625,.4375)[$bar]))
            $graphics.FillRectangle($foreground,[single]($center-$knob/2),[single]($knobCenter-$width/2),[single]$knob,[single]$width)
        }
        $stream=New-Object IO.MemoryStream
        $bitmap.Save($stream,[Drawing.Imaging.ImageFormat]::Png)
        $bytes=$stream.ToArray();$stream.Dispose()
        $frames+=,@{Size=$size;Data=$bytes}
        if($size -eq 64){[IO.File]::WriteAllBytes((Join-Path $PSScriptRoot 'NovaMix.png'),$bytes)}
        $path.Dispose();$background.Dispose();$foreground.Dispose()
    } finally {$graphics.Dispose();$bitmap.Dispose()}
}
$file=[IO.File]::Create((Join-Path $PSScriptRoot 'NovaMix.ico'))
$writer=New-Object IO.BinaryWriter($file)
try {
    $writer.Write([uint16]0);$writer.Write([uint16]1);$writer.Write([uint16]$frames.Count)
    $offset=6+16*$frames.Count
    foreach($frame in $frames) {
        $dimension=if($frame.Size -eq 256){0}else{$frame.Size}
        $writer.Write([byte]$dimension);$writer.Write([byte]$dimension);$writer.Write([byte]0);$writer.Write([byte]0)
        $writer.Write([uint16]1);$writer.Write([uint16]32);$writer.Write([uint32]$frame.Data.Length);$writer.Write([uint32]$offset)
        $offset+=$frame.Data.Length
    }
    foreach($frame in $frames){$writer.Write([byte[]]$frame.Data)}
} finally {$writer.Dispose();$file.Dispose()}
Write-Output 'Generated centred 16/20/24/32/40/48/64/128/256px ICO frames and native UI PNG.'
