@php($name = 'Ryan')

@capture($hello, $name)
    Hello, {{ $name }}!
@endcapture

{{ $hello('John') }}
