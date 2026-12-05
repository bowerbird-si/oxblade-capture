@foreach ($items as $item)
    @capture($hello, $suffix)
        {{ $item }}{{ $suffix }}
    @endcapture
    B: {{ $hello('!') }}
@endforeach
A: {{ $hello('?') }}
