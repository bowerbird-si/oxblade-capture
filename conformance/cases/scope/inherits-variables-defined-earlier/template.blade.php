@php($name = 'sky')

@capture($hello)
    Hello, {{ $name }}!
@endcapture

{{ $hello() }}
