@foreach ($rows as $r)
    @capture($cell, $v)
        <td>{{ $r['name'] }}={{ $v }}</td>
    @endcapture
@endforeach
<table>@foreach ($cols as $c){{ $cell($c) }}@endforeach</table>
