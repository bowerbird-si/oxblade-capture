@capture($f, $g = strtoupper('hi'))
    [{{ $g }}]
@endcapture

{{ $f() }}
