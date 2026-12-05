@foreach ($items as $item)
    @capture($f)
        [{{ $loop->index }}:{{ $item }}]
    @endcapture
@endforeach
A: {{ $f() }}
