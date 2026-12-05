@capture($c, $n)
    @php($doubled = $n * 2)
    {{ $doubled }}
@endcapture

A: {{ $c(2) }}
B: {{ $c(3) }}
C: {{ isset($doubled) ? 'leaked' : 'local' }}
