@capture($f, &$x)
    [{{ $x }}]
@endcapture
@php($v = 1)
{{ $f($v) }}|{{ $v }}
