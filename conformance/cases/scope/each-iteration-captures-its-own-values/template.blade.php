@foreach ($items as $k => $item)
    @capture($f)
        [{{ $loop->iteration }}/{{ $loop->count }}:{{ $k }}={{ $item }}]
    @endcapture
    {{ $f() }}
@endforeach
