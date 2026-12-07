$ErrorActionPreference = "Stop"

Add-Type -AssemblyName System.Drawing

$root = Split-Path -Parent $PSScriptRoot
$assets = Join-Path $root "assets"
New-Item -ItemType Directory -Force -Path $assets | Out-Null

$sizes = @(16, 20, 24, 32, 40, 48, 64, 128, 256)
# Palette Fluent : accent Windows 11 et texte posé dessus (identique à theme.rs).
$accent = [System.Drawing.Color]::FromArgb(255, 0x60, 0xCD, 0xFF)
$accentText = [System.Drawing.Color]::FromArgb(255, 0x0A, 0x14, 0x1A)

function New-IconPng([int]$size) {
    $bmp = [System.Drawing.Bitmap]::new(
        $size,
        $size,
        [System.Drawing.Imaging.PixelFormat]::Format32bppArgb
    )
    $graphics = [System.Drawing.Graphics]::FromImage($bmp)

    try {
        $graphics.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
        $graphics.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
        $graphics.Clear([System.Drawing.Color]::Transparent)

        $inset = [Math]::Max(1.0, $size * 0.035)
        $rect = [System.Drawing.RectangleF]::new(
            $inset,
            $inset,
            $size - 2.0 * $inset,
            $size - 2.0 * $inset
        )
        $radius = $size * 0.22
        $diameter = 2.0 * $radius

        $rounded = New-Object System.Drawing.Drawing2D.GraphicsPath
        $rounded.AddArc($rect.X, $rect.Y, $diameter, $diameter, 180.0, 90.0)
        $rounded.AddArc($rect.Right - $diameter, $rect.Y, $diameter, $diameter, 270.0, 90.0)
        $rounded.AddArc(
            $rect.Right - $diameter,
            $rect.Bottom - $diameter,
            $diameter,
            $diameter,
            0.0,
            90.0
        )
        $rounded.AddArc(
            $rect.X,
            $rect.Bottom - $diameter,
            $diameter,
            $diameter,
            90.0,
            90.0
        )
        $rounded.CloseFigure()

        # Tuile plate façon Fluent (aucun dégradé) : accent Windows 11 uni.
        $fill = [System.Drawing.SolidBrush]::new($accent)
        $graphics.FillPath($fill, $rounded)

        # Cœur : même motif que le logo de l'accueil, en texte posé sur l'accent.
        $x0 = $size * 0.225
        $y0 = $size * 0.28
        $sx = $size * 0.55
        $sy = $size * 0.48
        $heart = New-Object System.Drawing.Drawing2D.GraphicsPath
        $heart.StartFigure()
        $heart.AddBezier(
            $x0 + 0.50 * $sx, $y0 + 0.95 * $sy,
            $x0 + 0.10 * $sx, $y0 + 0.65 * $sy,
            $x0 + 0.00 * $sx, $y0 + 0.35 * $sy,
            $x0 + 0.10 * $sx, $y0 + 0.20 * $sy
        )
        $heart.AddBezier(
            $x0 + 0.10 * $sx, $y0 + 0.20 * $sy,
            $x0 + 0.20 * $sx, $y0 + 0.02 * $sy,
            $x0 + 0.42 * $sx, $y0 + 0.08 * $sy,
            $x0 + 0.50 * $sx, $y0 + 0.25 * $sy
        )
        $heart.AddBezier(
            $x0 + 0.50 * $sx, $y0 + 0.25 * $sy,
            $x0 + 0.58 * $sx, $y0 + 0.08 * $sy,
            $x0 + 0.80 * $sx, $y0 + 0.02 * $sy,
            $x0 + 0.90 * $sx, $y0 + 0.20 * $sy
        )
        $heart.AddBezier(
            $x0 + 0.90 * $sx, $y0 + 0.20 * $sy,
            $x0 + 1.00 * $sx, $y0 + 0.35 * $sy,
            $x0 + 0.90 * $sx, $y0 + 0.65 * $sy,
            $x0 + 0.50 * $sx, $y0 + 0.95 * $sy
        )
        $heart.CloseFigure()
        $heartBrush = [System.Drawing.SolidBrush]::new($accentText)
        $graphics.FillPath($heartBrush, $heart)

        $heart.Dispose()
        $heartBrush.Dispose()
        $fill.Dispose()
        $rounded.Dispose()

        $stream = New-Object System.IO.MemoryStream
        $bmp.Save($stream, [System.Drawing.Imaging.ImageFormat]::Png)
        return ,$stream.ToArray()
    }
    finally {
        $graphics.Dispose()
        $bmp.Dispose()
    }
}

$images = @()
foreach ($size in $sizes) {
    $png = New-IconPng $size
    $images += [pscustomobject]@{
        Size = $size
        Data = $png
    }
}

$pngPath = Join-Path $assets "filedater.png"
[System.IO.File]::WriteAllBytes($pngPath, $images[-1].Data)

$icoPath = Join-Path $assets "filedater.ico"
$stream = New-Object System.IO.MemoryStream
$writer = New-Object System.IO.BinaryWriter($stream)

try {
    $writer.Write([UInt16]0)
    $writer.Write([UInt16]1)
    $writer.Write([UInt16]$images.Count)

    $offset = 6 + 16 * $images.Count
    foreach ($image in $images) {
        $dimension = if ($image.Size -ge 256) { 0 } else { $image.Size }
        $writer.Write([Byte]$dimension)
        $writer.Write([Byte]$dimension)
        $writer.Write([Byte]0)
        $writer.Write([Byte]0)
        $writer.Write([UInt16]1)
        $writer.Write([UInt16]32)
        $writer.Write([UInt32]$image.Data.Length)
        $writer.Write([UInt32]$offset)
        $offset += $image.Data.Length
    }

    foreach ($image in $images) {
        $writer.Write([byte[]]$image.Data)
    }

    $writer.Flush()
    [System.IO.File]::WriteAllBytes($icoPath, $stream.ToArray())
}
finally {
    $writer.Dispose()
    $stream.Dispose()
}

Get-Item $pngPath, $icoPath | Select-Object FullName, Length
