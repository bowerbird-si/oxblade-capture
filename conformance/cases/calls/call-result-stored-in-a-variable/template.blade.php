@capture($f, $x)
    v{{ $x }}
@endcapture
@php($r = $f(1))
A: [{{ $r }}]
