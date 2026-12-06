@capture($f, $g = fn ($a, $b) => $a)
    [{{ $g(1, 2) }}]
@endcapture

{{ $f() }}
