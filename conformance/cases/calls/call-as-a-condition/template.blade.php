@capture($f, $n)
    v{{ $n }}
@endcapture
@if ($f('x')) yes @else no @endif
