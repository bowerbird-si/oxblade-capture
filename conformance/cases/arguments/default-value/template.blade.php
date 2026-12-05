@capture($hello, $name, $greeting = 'Hello')
    {{ $greeting }}, {{ $name }}!
@endcapture

{{ $hello('Ryan') }}
{{ $hello('Dan', 'Yo') }}
