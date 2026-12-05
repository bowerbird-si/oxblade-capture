@capture($f, int $n)
    [{{ $n + 1 }}]
@endcapture
{{ $f('nope') }}
