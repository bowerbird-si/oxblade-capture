@capture($f, $e = PHP_EOL, $m = PHP_INT_MAX, $l = ['a', 'b'])
    [{{ strlen($e) }}|{{ $m }}|{{ count($l) }}]
@endcapture

{{ $f() }}
