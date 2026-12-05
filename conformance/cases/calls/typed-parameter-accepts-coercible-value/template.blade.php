@capture($f, int $n)
    [{{ $n + 1 }}]
@endcapture
{{ $f(1) }}|{{ $f('2') }}
