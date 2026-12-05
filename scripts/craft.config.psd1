@{
    Name        = 'boardcraft'
    Display     = 'BoardCraft'
    AppPackage  = 'boardcraft-app'
    AppBin      = 'boardcraft-app'
    AppSmoke    = @('--smoke')
    CliPackage  = 'boardcraft-mcp'
    CliBin      = 'boardcraft-mcp'
    CliSmoke    = @('--db', '{db}', 'status')
    McpPackage  = 'boardcraft-mcp'
    McpBin      = 'boardcraft-mcp'
    McpArgs     = @('mcp')
    Installer   = $true
    Mcpb        = $false
    Floor       = $true
}